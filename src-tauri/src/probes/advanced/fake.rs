//! Driver falso para os testes: responde por (função, entrada), registra
//! cada chamada com os locks que estavam tomados nela e pode simular falta
//! de permissão ou falha ao carregar.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use super::driver::{DriverError, ModuleId, PawnExecutor, PawnRuntime};

#[derive(Debug, Clone)]
pub enum Reply {
    Ok(Vec<u64>),
    Err(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockKind {
    Pci,
    Smbus,
}

/// Uma chamada ao driver e os locks que a protegiam.
#[derive(Debug, Clone)]
pub struct Call {
    pub function: String,
    pub input: Vec<u64>,
    pub pci_held: bool,
    pub smbus_held: bool,
}

type Key = (String, Vec<u64>);

#[derive(Default)]
struct State {
    replies: HashMap<Key, Reply>,
    /// Respostas consumidas em ordem; a última se repete.
    sequences: HashMap<Key, VecDeque<Reply>>,
    defaults: HashMap<String, Reply>,
    calls: Vec<Call>,
    open_errors: HashMap<ModuleId, DriverError>,
    opened: usize,
    pci_held: usize,
    smbus_held: usize,
    pci_acquired: usize,
    smbus_acquired: usize,
}

#[derive(Clone, Default)]
pub struct FakeRuntime {
    state: Arc<Mutex<State>>,
}

impl FakeRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    pub fn reply(&self, function: &str, input: &[u64], reply: Reply) {
        self.lock()
            .replies
            .insert((function.to_string(), input.to_vec()), reply);
    }

    /// Respostas diferentes a cada chamada com a mesma entrada.
    pub fn reply_sequence(&self, function: &str, input: &[u64], replies: Vec<Reply>) {
        self.lock()
            .sequences
            .insert((function.to_string(), input.to_vec()), replies.into());
    }

    pub fn default_reply(&self, function: &str, reply: Reply) {
        self.lock().defaults.insert(function.to_string(), reply);
    }

    pub fn fail_open(&self, module: ModuleId, error: DriverError) {
        self.lock().open_errors.insert(module, error);
    }

    pub fn calls(&self) -> Vec<(String, Vec<u64>)> {
        self.lock()
            .calls
            .iter()
            .map(|c| (c.function.clone(), c.input.clone()))
            .collect()
    }

    pub fn calls_with_locks(&self) -> Vec<Call> {
        self.lock().calls.clone()
    }

    /// Quantas vezes o lock foi adquirido.
    pub fn lock_count(&self, kind: LockKind) -> usize {
        let state = self.lock();
        match kind {
            LockKind::Pci => state.pci_acquired,
            LockKind::Smbus => state.smbus_acquired,
        }
    }

    pub fn opened(&self) -> usize {
        self.lock().opened
    }

    fn acquire(&self, kind: LockKind) -> Box<dyn std::any::Any> {
        let mut state = self.lock();
        match kind {
            LockKind::Pci => {
                state.pci_held += 1;
                state.pci_acquired += 1;
            }
            LockKind::Smbus => {
                state.smbus_held += 1;
                state.smbus_acquired += 1;
            }
        }
        Box::new(FakeLock {
            state: self.state.clone(),
            kind,
        })
    }
}

struct FakeLock {
    state: Arc<Mutex<State>>,
    kind: LockKind,
}

impl Drop for FakeLock {
    fn drop(&mut self) {
        let mut state = self.state.lock().unwrap();
        match self.kind {
            LockKind::Pci => state.pci_held -= 1,
            LockKind::Smbus => state.smbus_held -= 1,
        }
    }
}

impl PawnRuntime for FakeRuntime {
    fn open(&self, module: ModuleId, _blob: &[u8]) -> Result<Box<dyn PawnExecutor>, DriverError> {
        let mut state = self.lock();
        if let Some(err) = state.open_errors.get(&module) {
            return Err(err.clone());
        }
        state.opened += 1;
        Ok(Box::new(FakeExecutor {
            state: self.state.clone(),
        }))
    }

    fn lock_smbus(&self) -> Result<Box<dyn std::any::Any>, DriverError> {
        Ok(self.acquire(LockKind::Smbus))
    }

    fn lock_pci(&self) -> Result<Box<dyn std::any::Any>, DriverError> {
        Ok(self.acquire(LockKind::Pci))
    }
}

struct FakeExecutor {
    state: Arc<Mutex<State>>,
}

impl PawnExecutor for FakeExecutor {
    fn execute(
        &mut self,
        function: &str,
        input: &[u64],
        _out_len: usize,
    ) -> Result<Vec<u64>, DriverError> {
        let mut state = self.state.lock().unwrap();
        let call = Call {
            function: function.to_string(),
            input: input.to_vec(),
            pci_held: state.pci_held > 0,
            smbus_held: state.smbus_held > 0,
        };
        state.calls.push(call);
        let key = (function.to_string(), input.to_vec());
        let sequenced = state.sequences.get_mut(&key).and_then(|queue| {
            if queue.len() > 1 {
                queue.pop_front()
            } else {
                queue.front().cloned()
            }
        });
        let reply = sequenced
            .or_else(|| state.replies.get(&key).cloned())
            .or_else(|| state.defaults.get(function).cloned())
            // Sem resposta configurada: o módulo "não implementa" a leitura.
            .unwrap_or(Reply::Err(0x8000_4001_u32 as i32));
        match reply {
            Reply::Ok(values) => Ok(values),
            Reply::Err(hresult) => Err(DriverError::Execute {
                function: function.to_string(),
                hresult,
            }),
        }
    }
}
