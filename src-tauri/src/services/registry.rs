use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub async fn configure_mpc_registry(player_type: &str, port: u16) -> Result<(), String> {
    let key_path = if player_type.to_lowercase().contains("mpc-be") {
        r"HKCU\Software\MPC-BE\Settings"
    } else {
        r"HKCU\Software\MPC-HC\MPC-HC\Settings"
    };

    let entries = [
        ("EnableWebServer", 1u32),
        ("WebServerPort", port as u32),
        ("WebServerLocalhostOnly", 1u32),
        ("WebUIEnablePreview", 1u32),
    ];

    for (name, val) in entries {
        let mut cmd = Command::new("reg.exe");
        cmd.args([
            "add",
            key_path,
            "/v",
            name,
            "/t",
            "REG_DWORD",
            "/d",
            &val.to_string(),
            "/f",
        ]);

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let _ = cmd.output();
    }

    Ok(())
}

