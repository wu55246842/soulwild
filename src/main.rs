mod brain;
mod cloud;
mod server;
mod sim;
#[cfg(test)]
mod tests;
mod world;
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

// A Windows job closes the model even if the console is closed abruptly.
#[cfg(windows)]
fn contain(child: &Child) -> Option<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::*;
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job == 0 {
            return None;
        }
        let handle = OwnedHandle::from_raw_handle(job as _);
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as _,
            std::mem::size_of_val(&info) as u32,
        ) == 0
            || AssignProcessToJobObject(job, child.as_raw_handle() as _) == 0
        {
            return None;
        }
        Some(handle)
    }
}
struct Model(
    Child,
    u16,
    #[cfg(windows)] Option<std::os::windows::io::OwnedHandle>,
);
impl Drop for Model {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn start_model(root: &std::path::Path) -> Option<Model> {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .ok()?
        .local_addr()
        .ok()?
        .port();
    let mut cmd = Command::new(root.join("runtime/llama/llama-server.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let child = cmd
        .arg("-m")
        .arg(root.join("runtime/qwen.gguf"))
        .args([
            "-t",
            "4",
            "-c",
            "4096",
            "-np",
            "1",
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--no-ui",
            "--no-warmup",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    #[cfg(windows)]
    let job = contain(&child);
    let mut model = Model(
        child,
        port,
        #[cfg(windows)]
        job,
    );
    for _ in 0..100 {
        if model.0.try_wait().ok()?.is_some() {
            return None;
        }
        if std::net::TcpStream::connect_timeout(
            &([127, 0, 0, 1], port).into(),
            Duration::from_millis(80),
        )
        .is_ok()
        {
            std::thread::sleep(Duration::from_secs(2));
            return Some(model);
        }
        std::thread::sleep(Duration::from_millis(120))
    }
    None
}
#[tokio::main]
async fn main() {
    let root = std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.ancestors()
                .skip(1)
                .take(3)
                .find(|p| p.join("runtime").is_dir() || p.join("Cargo.toml").is_file())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let qa = std::env::args().any(|a| a == "--test-world");
    let port = if qa { 4388 } else { 4387 };
    if std::net::TcpStream::connect_timeout(
        &([127, 0, 0, 1], port).into(),
        Duration::from_millis(200),
    )
    .is_ok()
    {
        println!("Port in use. Check http://127.0.0.1:{port}/");
        return;
    }
    println!("Starting Soulwild. Once ready, open http://127.0.0.1:{port}/");
    std::fs::create_dir_all(root.join("saves")).unwrap();
    let file = root.join(if qa {
        "saves/check.json"
    } else {
        "saves/world.json"
    });
    let model = if std::env::args().any(|a| a == "--local") {
        start_model(&root)
    } else {
        None
    };
    println!("Local model: {}", model.is_some());
    server::run(port, file, model.as_ref().map(|m| m.1)).await
}
