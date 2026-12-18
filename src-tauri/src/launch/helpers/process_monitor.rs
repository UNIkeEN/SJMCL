use sjmcl_types::error::SJMCLResult;
use std::collections::HashMap;
use std::fs::File;
use std::io::prelude::*;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fs, thread};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Emitter, Manager};
use tokio;

use crate::instance::models::misc::Instance;
use crate::launch::constants::*;
use crate::launch::models::{LaunchError, LaunchingState};
use crate::launcher_config::models::{LauncherVisiablity, ProcessPriority};
use crate::utils::shell::execute_command_line;
use crate::utils::window::create_webview_window;

const POLLING_OPERATION_INTERVAL_MS: u64 = 2000;
/// Bound queued log lines so a slow disk or webview applies backpressure to the
/// output readers instead of letting launcher memory grow without limit.
const LOG_CHANNEL_CAPACITY: usize = 4096;

/// Shared, buffered game log file. Both output pipes append through the same writer
/// so the file keeps a single write order.
type SharedLogFile = Arc<Mutex<BufWriter<File>>>;

/// Collects lines from both output pipes and forwards them in batches.
///
/// A line is emitted as soon as it is received: the sink drains everything already
/// queued before sending, so a burst becomes one IPC event instead of thousands,
/// while a lone line is never delayed waiting for more output.
struct LogSink {
  app: AppHandle,
  label: String,
  display_log_window: bool,
  log_file: SharedLogFile,
  rx: Receiver<String>,
  pending: Vec<String>,
}

impl LogSink {
  fn spawn(
    app: AppHandle,
    label: String,
    display_log_window: bool,
    log_file: SharedLogFile,
    rx: Receiver<String>,
  ) -> thread::JoinHandle<()> {
    thread::spawn(move || {
      let mut sink = LogSink {
        app,
        label,
        display_log_window,
        log_file,
        rx,
        pending: Vec::new(),
      };
      sink.run();
    })
  }

  fn run(&mut self) {
    // Bound the batch so one enormous burst cannot create a huge IPC payload.
    const MAX_BATCH: usize = 512;

    loop {
      match self.rx.recv_timeout(Duration::from_millis(20)) {
        Ok(line) => {
          self.pending.push(line);
          // Drain what is already queued; this coalesces bursts without adding latency
          // for the first line.
          while self.pending.len() < MAX_BATCH {
            match self.rx.try_recv() {
              Ok(line) => self.pending.push(line),
              Err(_) => break,
            }
          }
          self.flush();
        }
        // No output for a while: flush anything collected by a previous partial batch.
        Err(RecvTimeoutError::Timeout) => self.flush(),
        // All output pipes closed (process exited).
        Err(RecvTimeoutError::Disconnected) => {
          self.flush();
          break;
        }
      }
    }
  }

  fn flush(&mut self) {
    if self.pending.is_empty() {
      return;
    }

    if let Ok(mut writer) = self.log_file.lock() {
      for line in &self.pending {
        if writeln!(writer, "{line}").is_err() {
          break;
        }
      }
      let _ = writer.flush();
    }

    if self.display_log_window {
      let _ = self
        .app
        .emit_to(&self.label, GAME_PROCESS_OUTPUT_EVENT, &self.pending);
    }

    self.pending.clear();
  }
}

struct OutputPipe<T: Read + Send + 'static> {
  out: T,
  tx: SyncSender<String>,
  start_time: Arc<Mutex<Option<Instant>>>,
  ready_tx: Sender<()>,
  game_ready_flag: Arc<AtomicBool>,
}

impl<T: Read + Send + 'static> OutputPipe<T> {
  fn listen_from_output(self) -> thread::JoinHandle<()> {
    thread::spawn(move || {
      let reader = BufReader::new(self.out);
      for line in reader.lines().map_while(Result::ok) {
        // the first time when log contains 'render thread', 'lwjgl version', or 'lwjgl openal', send signal to launch command, close frontend modal.
        if !self.game_ready_flag.load(Ordering::SeqCst)
          && READY_FLAG.iter().any(|p| line.to_lowercase().contains(p))
        {
          self.game_ready_flag.store(true, Ordering::SeqCst);
          // record Instant::now as game start time
          let mut start_time_lock = self.start_time.lock().unwrap();
          if start_time_lock.is_none() {
            *start_time_lock = Some(Instant::now());
          }
          let _ = self.ready_tx.send(());
        }
        let _ = self.tx.send(line);
      }
    })
  }
}

pub async fn record_play_time(app: AppHandle, start_time: Instant, instance_id: String) {
  let instance_in_mem = {
    let binding = app.state::<Mutex<HashMap<String, Instance>>>();

    binding.lock().unwrap().get(&instance_id).cloned()
  };

  if let Some(instance_in_mem) = instance_in_mem {
    // load newest play time in instance config from disk
    let mut instance = instance_in_mem
      .load_json_cfg()
      .await
      .unwrap_or(instance_in_mem);

    let elapsed = start_time.elapsed().as_secs() as u128;
    instance.play_time = instance.play_time.saturating_add(elapsed);

    let _ = instance.save_json_cfg().await;
  }
}

pub async fn monitor_process(
  app: AppHandle,
  id: u64,
  mut child: Child,
  instance_id: String,
  display_log_window: bool,
  custom_title: &str,
  launcher_visibility: LauncherVisiablity,
  ready_tx: Sender<()>,
  post_exit_command: Option<String>,
) -> SJMCLResult<()> {
  // create unique log window
  let label = format!("game_log_{id}");
  let log_file_path = app
    .path()
    .resolve::<PathBuf>(format!("game/{label}.log").into(), BaseDirectory::AppLog)?;
  if let Some(parent_dir) = log_file_path.parent() {
    fs::create_dir_all(parent_dir)?;
  }

  let log_file: SharedLogFile = Arc::new(Mutex::new(BufWriter::with_capacity(
    64 * 1024,
    std::fs::OpenOptions::new()
      .create_new(true)
      .write(true)
      .read(true)
      .open(&log_file_path)?,
  )));

  let log_window = if display_log_window {
    create_webview_window(&app, &label, "game_log", None, true)
      .await
      .ok()
  } else {
    None
  };

  let game_ready_flag = Arc::new(AtomicBool::new(false));
  let start_time: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None)); // used to calculate play time

  let (log_tx, log_rx) = mpsc::sync_channel::<String>(LOG_CHANNEL_CAPACITY);
  let log_sink = LogSink::spawn(
    app.clone(),
    label.clone(),
    display_log_window,
    log_file.clone(),
    log_rx,
  );

  let stdout = child.stdout.take().map(|out| {
    (OutputPipe {
      out,
      tx: log_tx.clone(),
      start_time: start_time.clone(),
      ready_tx: ready_tx.clone(),
      game_ready_flag: game_ready_flag.clone(),
    })
    .listen_from_output()
  });

  // handle game process stderr
  let stderr = child.stderr.take().map(|out| {
    (OutputPipe {
      out,
      tx: log_tx.clone(),
      start_time: start_time.clone(),
      ready_tx: ready_tx.clone(),
      game_ready_flag: game_ready_flag.clone(),
    })
    .listen_from_output()
  });
  drop(log_tx);

  // polling thread (for changing window title, etc.)
  let stop_polling_flag = Arc::new(AtomicBool::new(false));
  {
    let stop_polling_flag = stop_polling_flag.clone();
    let pid = child.id();
    let custom_title = custom_title.to_string();
    thread::spawn(move || {
      while !stop_polling_flag.load(Ordering::SeqCst) {
        thread::sleep(std::time::Duration::from_millis(
          POLLING_OPERATION_INTERVAL_MS,
        ));
        let _ = change_process_window_title(pid, &custom_title).is_err();
      }
    });
  };

  // handle game process exit
  let instance_id_clone = instance_id.clone();
  let game_ready_flag = game_ready_flag.clone();
  let stop_polling_flag = stop_polling_flag.clone();

  tokio::spawn(async move {
    let exit_ok = match child.wait() {
      Ok(status) => {
        if let Some(h) = stdout {
          let _ = h.join();
        }

        if let Some(h) = stderr {
          let _ = h.join();
        }

        // Output pipes are closed, so the sink flushes its remainder and exits.
        let _ = log_sink.join();

        if !game_ready_flag.load(Ordering::SeqCst) {
          false
        } else {
          if let Ok(mut writer) = log_file.lock() {
            let _ = writer.flush();
          }
          status.success()
        }
      }

      Err(e) => {
        if let Ok(mut writer) = log_file.lock() {
          let _ = writeln!(writer, "[FATAL] Game process was killed Reason: {e}.");
          let _ = writer.flush();
        }
        false
      }
    };

    stop_polling_flag.store(true, Ordering::SeqCst);
    drop(log_file);
    // handle launcher main window visiablity
    match launcher_visibility {
      LauncherVisiablity::RunningHidden => {
        let main_window = app.get_webview_window("main").expect("no main window");
        let _ = main_window.show();
        let _ = main_window.set_focus();
      }
      LauncherVisiablity::StartHidden => {
        // If the main window is still hidden (not shown again due to the single instance plugin when the user runs the launcher again), exit the launcher process
        let main_window = app.get_webview_window("main").expect("no main window");
        if let Ok(is_visible) = main_window.is_visible() {
          if !is_visible {
            app.exit(0);
            return;
          }
        } else {
          app.exit(0);
          return;
        }
      }
      _ => {}
    }

    let start_time_lock = *start_time.lock().unwrap();
    if let Some(start_time) = start_time_lock {
      record_play_time(app.clone(), start_time, instance_id_clone).await;
    }

    if exit_ok {
      if let Some(ref window) = log_window {
        let _ = window.destroy();
      }

      let launching_queue_state = app.state::<Mutex<Vec<LaunchingState>>>();
      let mut launching_queue = launching_queue_state.lock().unwrap();
      launching_queue.retain(|state| state.id != id);
    } else {
      let launching_option = {
        let launching_queue_state = app.state::<Mutex<Vec<LaunchingState>>>();
        let launching_queue = launching_queue_state.lock().unwrap();
        launching_queue.iter().find(|s| s.id == id).cloned()
      };

      if let Some(launching) = launching_option {
        if launching.current_step == 0 {
          // it was marked as manually cancelled, then remove from launching_queue and not show game error window
          let launching_queue_state = app.state::<Mutex<Vec<LaunchingState>>>();
          let mut launching_queue = launching_queue_state.lock().unwrap();
          launching_queue.retain(|state| state.id != id);
        } else {
          let _ =
            create_webview_window(&app, &format!("game_error_{id}"), "game_error", None, true)
              .await
              .unwrap();
        }
      }
    }

    if let Some(cmdline) = post_exit_command.as_ref().filter(|s| !s.trim().is_empty()) {
      let _ = execute_command_line(cmdline);
    }
  });

  Ok(())
}

pub fn kill_process(pid: u32) -> SJMCLResult<()> {
  // KNOWN ISSUE: kill process means exit abnormally, which will not close the game-log window automatically.
  #[cfg(any(target_os = "linux", target_os = "macos"))]
  {
    Command::new("kill")
      .args(["-9", &pid.to_string()])
      .output()
      .map_err(|_| LaunchError::KillProcessFailed)?;
  }

  #[cfg(target_os = "windows")]
  {
    use std::os::windows::process::CommandExt;

    Command::new("taskkill")
      .args(["/F", "/T", "/PID", &pid.to_string()])
      .creation_flags(0x08000000) // CREATE_NO_WINDOW
      .output()
      .map_err(|_| LaunchError::KillProcessFailed)?;
  }

  Ok(())
}

pub fn set_process_priority(pid: u32, priority: &ProcessPriority) -> SJMCLResult<()> {
  #[cfg(any(target_os = "macos", target_os = "linux"))]
  {
    let nice_value = match *priority {
      ProcessPriority::Low => 5,
      ProcessPriority::BelowNormal => 1,
      ProcessPriority::Normal => 0,
      // FIXME: above normal need permission
      ProcessPriority::AboveNormal => -1,
      ProcessPriority::High => -5,
    };

    let _ = Command::new("renice")
      .args([nice_value.to_string(), "-p".to_string(), pid.to_string()])
      .output()
      .map_err(|_| LaunchError::SetProcessPriorityFailed)?;
  }

  #[cfg(target_os = "windows")]
  {
    use winapi::shared::minwindef::{DWORD, FALSE};
    use winapi::um::handleapi::CloseHandle;
    use winapi::um::processthreadsapi::{OpenProcess, SetPriorityClass};
    use winapi::um::winbase::{
      ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, HIGH_PRIORITY_CLASS,
      IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
    };
    use winapi::um::winnt::PROCESS_SET_INFORMATION;

    unsafe {
      let h_process = OpenProcess(PROCESS_SET_INFORMATION, FALSE, pid as DWORD);
      if h_process.is_null() {
        return Err(LaunchError::SetProcessPriorityFailed.into());
      }

      let priority_class = match *priority {
        ProcessPriority::Low => IDLE_PRIORITY_CLASS,
        ProcessPriority::BelowNormal => BELOW_NORMAL_PRIORITY_CLASS,
        ProcessPriority::Normal => NORMAL_PRIORITY_CLASS,
        ProcessPriority::AboveNormal => ABOVE_NORMAL_PRIORITY_CLASS,
        ProcessPriority::High => HIGH_PRIORITY_CLASS,
      };

      if SetPriorityClass(h_process, priority_class) == 0 {
        CloseHandle(h_process);
        return Err(LaunchError::SetProcessPriorityFailed.into());
      }

      CloseHandle(h_process);
    }
  }

  Ok(())
}

pub fn change_process_window_title(pid: u32, new_title: &str) -> SJMCLResult<()> {
  if new_title.trim().is_empty() {
    return Ok(());
  }
  #[cfg(target_os = "windows")]
  {
    use std::ffi::OsStr;
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;
    use winapi::shared::minwindef::{BOOL, DWORD, LPARAM, TRUE};
    use winapi::shared::windef::HWND;
    use winapi::um::winnt::LPCWSTR;
    use winapi::um::winuser::{EnumWindows, GetWindowThreadProcessId, SetWindowTextW};
    let new_title = new_title.to_string();
    let closure = |hwnd: HWND| unsafe {
      let mut window_pid: DWORD = 0;
      GetWindowThreadProcessId(hwnd, &mut window_pid);
      if window_pid == pid {
        let new_title: Vec<u16> = OsStr::new(&new_title)
          .encode_wide()
          .chain(once(0))
          .collect();
        SetWindowTextW(hwnd, new_title.as_ptr() as LPCWSTR);
      }
    };
    type ForEachCallback<'a> = Box<dyn FnMut(HWND) + 'a>;
    let wrapper: ForEachCallback = Box::new(closure);
    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
      if let Some(boxed) = unsafe { (lparam as *mut ForEachCallback).as_mut() } {
        (*boxed)(hwnd);
      }
      TRUE
    }
    unsafe {
      EnumWindows(Some(enum_proc), &wrapper as *const _ as LPARAM);
    }
  }

  #[cfg(any(target_os = "macos", target_os = "linux"))]
  {
    // not support yet.
    let _ = (pid, new_title, LaunchError::ChangeWindowTitleFailed); // avoid unused warning
  }

  Ok(())
}
