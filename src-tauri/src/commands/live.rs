use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MIN_INTERVAL: Duration = Duration::from_millis(500);
const STOP_POLL: Duration = Duration::from_millis(50);

/// Registro de um stream ao vivo por domínio (CPU, memória).
///
/// Cada `start` ganha um id novo e cancela o anterior. `stop(id)` só para o
/// stream daquele id: um `stop` atrasado de uma aba que já saiu não derruba
/// o stream que a aba nova acabou de abrir.
#[derive(Default)]
pub struct LiveStream {
    current: Mutex<Option<(u64, Arc<AtomicBool>)>>,
    next_id: AtomicU64,
}

impl LiveStream {
    pub fn register(&self) -> (u64, Arc<AtomicBool>) {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
        let flag = Arc::new(AtomicBool::new(false));
        let mut guard = self.current.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, previous)) = guard.replace((id, flag.clone())) {
            previous.store(true, Ordering::SeqCst);
        }
        (id, flag)
    }

    pub fn stop(&self, id: u64) -> bool {
        let mut guard = self.current.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some((current, flag)) if *current == id => {
                flag.store(true, Ordering::SeqCst);
                *guard = None;
                true
            }
            _ => false,
        }
    }

    /// Roda `tick` numa thread dedicada até o stream ser cancelado. A thread
    /// é dona do estado do sampler (`System`, conexão WMI), que assim é
    /// reaproveitado entre ticks em vez de recriado a cada segundo.
    pub fn spawn<M, T>(&self, name: &str, interval_ms: u64, make_sampler: M) -> u64
    where
        M: FnOnce() -> T + Send + 'static,
        T: FnMut(),
    {
        let (id, stop) = self.register();
        let interval = Duration::from_millis(interval_ms).max(MIN_INTERVAL);
        let spawned = std::thread::Builder::new()
            .name(format!("{name}-live-{id}"))
            .spawn(move || {
                let mut sample = make_sampler();
                while !stop.load(Ordering::SeqCst) {
                    let started = Instant::now();
                    sample();
                    while started.elapsed() < interval && !stop.load(Ordering::SeqCst) {
                        std::thread::sleep(STOP_POLL);
                    }
                }
            });
        if let Err(err) = spawned {
            tracing::warn!(?err, "falha ao criar thread do stream {name}");
        }
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn novo_registro_cancela_o_anterior() {
        let live = LiveStream::default();
        let (first, first_flag) = live.register();
        let (second, second_flag) = live.register();
        assert_ne!(first, second);
        assert!(first_flag.load(Ordering::SeqCst));
        assert!(!second_flag.load(Ordering::SeqCst));
    }

    #[test]
    fn stop_atrasado_nao_derruba_o_stream_novo() {
        let live = LiveStream::default();
        let (first, _) = live.register();
        let (second, second_flag) = live.register();

        assert!(!live.stop(first));
        assert!(!second_flag.load(Ordering::SeqCst));

        assert!(live.stop(second));
        assert!(second_flag.load(Ordering::SeqCst));
        assert!(!live.stop(second));
    }

    #[test]
    fn spawn_para_a_thread_quando_o_stream_e_cancelado() {
        let live = LiveStream::default();
        let ticks = Arc::new(AtomicU64::new(0));
        let counter = ticks.clone();
        let id = live.spawn("teste", 0, move || {
            move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        });

        std::thread::sleep(Duration::from_millis(100));
        assert!(ticks.load(Ordering::SeqCst) >= 1);
        assert!(live.stop(id));

        std::thread::sleep(Duration::from_millis(150));
        let after_stop = ticks.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(700));
        assert_eq!(ticks.load(Ordering::SeqCst), after_stop);
    }
}
