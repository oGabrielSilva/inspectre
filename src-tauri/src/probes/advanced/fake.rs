//! Driver falso para os testes: responde por (função, entrada), registra
//! cada chamada e pode simular falta de permissão ou falha ao carregar.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::driver::{DriverError, ModuleId, PawnExecutor, PawnRuntime};

#[derive(Debug, Clone)]
pub enum Reply {
    Ok(Vec<u64>),
    Err(i32),
}

#[derive(Default)]
struct State {
    replies: HashMap<(String, Vec<u64>), Reply>,
    defaults: HashMap<String, Reply>,
    calls: Vec<(String, Vec<u64>)>,
    open_errors: HashMap<ModuleId, DriverError>,
    opened: usize,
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

    pub fn default_reply(&self, function: &str, reply: Reply) {
        self.lock().defaults.insert(function.to_string(), reply);
    }

    pub fn fail_open(&self, module: ModuleId, error: DriverError) {
        self.lock().open_errors.insert(module, error);
    }

    pub fn calls(&self) -> Vec<(String, Vec<u64>)> {
        self.lock().calls.clone()
    }

    pub fn opened(&self) -> usize {
        self.lock().opened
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
        state.calls.push((function.to_string(), input.to_vec()));
        let reply = state
            .replies
            .get(&(function.to_string(), input.to_vec()))
            .or_else(|| state.defaults.get(function))
            .cloned()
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
