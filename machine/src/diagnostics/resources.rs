// OUTFLŌ — THE MACHINE
// Owner: Diagnostic resource observation

use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessResources {
    pub cpu_time: Option<Duration>,
    pub working_set_bytes: Option<usize>,
    pub peak_working_set_bytes: Option<usize>,
}

#[cfg(windows)]
pub fn process_resources() -> ProcessResources {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    impl FileTime {
        fn duration(&self) -> Duration {
            let ticks =
                ((self.high as u64) << 32) | self.low as u64;

            Duration::from_nanos(ticks.saturating_mul(100))
        }
    }

    #[repr(C)]
    #[derive(Default)]
    struct MemoryCounters {
        cb: u32,
        page_faults: u32,
        peak_working_set: usize,
        working_set: usize,
        peak_paged_pool: usize,
        paged_pool: usize,
        peak_nonpaged_pool: usize,
        nonpaged_pool: usize,
        pagefile: usize,
        peak_pagefile: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;

        fn GetProcessTimes(
            process: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }

    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(
            process: *mut c_void,
            counters: *mut MemoryCounters,
            size: u32,
        ) -> i32;
    }

    let mut result = ProcessResources::default();

    let mut creation = FileTime::default();
    let mut exit = FileTime::default();
    let mut kernel = FileTime::default();
    let mut user = FileTime::default();

    let mut memory = MemoryCounters::default();
    memory.cb = std::mem::size_of::<MemoryCounters>() as u32;

    unsafe {
        let process = GetCurrentProcess();

        if GetProcessTimes(
            process,
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        ) != 0 {
            result.cpu_time =
                kernel.duration().checked_add(user.duration());
        }

        if GetProcessMemoryInfo(
            process,
            &mut memory,
            std::mem::size_of::<MemoryCounters>() as u32,
        ) != 0 {
            result.working_set_bytes = Some(memory.working_set);
            result.peak_working_set_bytes =
                Some(memory.peak_working_set);
        }
    }

    result
}

#[cfg(not(windows))]
pub fn process_resources() -> ProcessResources {
    ProcessResources::default()
}
