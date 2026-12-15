use crate::services::mpc::MpcBridgeService;
use crate::services::scanner::CourseScannerService;
use crate::services::storage::StorageService;
use crate::services::watcher::FileWatcherService;
use std::sync::Arc;

pub struct AppState {
    pub storage: Arc<StorageService>,
    pub scanner: Arc<CourseScannerService>,
    pub mpc: Arc<MpcBridgeService>,
    pub watcher: Arc<FileWatcherService>,
}

impl AppState {
    pub fn new() -> Self {
        let storage = Arc::new(StorageService::new());
        let scanner = Arc::new(CourseScannerService::new(Arc::clone(&storage)));
        let mpc = Arc::new(MpcBridgeService::new(Arc::clone(&storage)));
        let watcher = Arc::new(FileWatcherService::new());

        Self {
            storage,
            scanner,
            mpc,
            watcher,
        }
    }
}

