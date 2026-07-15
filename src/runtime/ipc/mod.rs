use alloc::collections::VecDeque;
use spin::Mutex;
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub struct IpcMessage {
    pub sender: u64,
    pub target: u64,
    pub payload: Vec<u8>,
}

// A simple global message queue for M11. 
// In the future, this will be per-process mailboxes.
static IPC_BUS: Mutex<VecDeque<IpcMessage>> = Mutex::new(VecDeque::new());
static IPC_HISTORY: Mutex<VecDeque<IpcMessage>> = Mutex::new(VecDeque::new());

pub fn init() {
    // IPC Initialization
}

pub fn send(msg: IpcMessage) {
    crate::runtime::metrics::METRICS.inc_ipc_messages();
    IPC_HISTORY.lock().push_back(msg.clone());
    if IPC_HISTORY.lock().len() > 50 {
        IPC_HISTORY.lock().pop_front();
    }
    IPC_BUS.lock().push_back(msg);
}

pub fn get_history() -> Vec<IpcMessage> {
    IPC_HISTORY.lock().iter().cloned().collect()
}

pub fn receive(pid: u64) -> Option<IpcMessage> {
    let mut bus = IPC_BUS.lock();
    if let Some(idx) = bus.iter().position(|m| m.target == pid) {
        bus.remove(idx)
    } else {
        None
    }
}
