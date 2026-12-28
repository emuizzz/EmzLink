use std::{env, path::PathBuf, process::Command};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let zapret_dir = manifest_dir.join("..").join("..").join("zapret");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let out_zip = out_dir.join("zapret.zip");

    println!("cargo:rerun-if-changed={}", zapret_dir.display());

    if zapret_dir.is_dir() {
        let _ = std::fs::remove_file(&out_zip);
        // Prefer system tar.exe (fast, built into Windows 10/11); fallback to PowerShell Compress-Archive.
        let tar_ok = Command::new("tar.exe")
            .args(["-a", "-c", "-f"])
            .arg(&out_zip)
            .arg("--exclude=.emz_run.bat")
            .arg("--exclude=lists/emz-list-general.txt")
            .arg("--exclude=lists/emz-list-google.txt")
            .arg("-C")
            .arg(&zapret_dir)
            .arg(".")
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if !tar_ok || !out_zip.is_file() {
            let ps = Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command"])
                .arg(format!(
                    "Compress-Archive -Path '{}\\*' -DestinationPath '{}' -Force",
                    zapret_dir.display(),
                    out_zip.display()
                ))
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ps {
                panic!("Failed to package zapret directory into zapret.zip");
            }
        }
    } else {
        panic!("zapret directory not found at {}", zapret_dir.display());
    }

    // EmzLink needs administrator rights (WinDivert driver), so the exe asks for UAC itself.
    let manifest = r#"
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;
    let attrs = tauri_build::Attributes::new()
        .windows_attributes(tauri_build::WindowsAttributes::new().app_manifest(manifest));
    tauri_build::try_build(attrs).expect("failed to run tauri-build");
}
