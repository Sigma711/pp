//! Launch Services handles normal opens. This lock also covers simultaneous
//! launches from different paths before the menu and event tap are created.
use std::{
    fs::{self, File},
    io,
    path::Path,
};

pub fn acquire(path: &Path) -> io::Result<Option<File>> {
    fs::create_dir_all(path)?;
    // The directory is stable across updates. No stale PID file survives a crash.
    let directory = File::open(path)?;
    match directory.try_lock() {
        Ok(()) => Ok(Some(directory)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(error)) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parallel_launches_have_one_owner_until_exit() {
        let path = std::env::temp_dir().join(format!("pp-instance-{}", std::process::id()));
        let owners: Vec<_> = std::thread::scope(|scope| {
            let attempts: Vec<_> = (0..16)
                .map(|_| scope.spawn(|| acquire(&path).unwrap()))
                .collect();
            attempts
                .into_iter()
                .filter_map(|t| t.join().unwrap())
                .collect()
        });
        assert_eq!(owners.len(), 1);
        assert!(acquire(&path).unwrap().is_none());
        drop(owners);
        assert!(acquire(&path).unwrap().is_some());
        std::fs::remove_dir_all(path).unwrap();
    }
}
