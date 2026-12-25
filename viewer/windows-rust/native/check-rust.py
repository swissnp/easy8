"""Compile the production P2P(A) Rust client without any cloud component or credentials."""
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

root = Path(os.environ['RUNNER_TEMP'])
work = root / 'rust-startup'
work.mkdir()
(work / 'src').mkdir()
(work / 'dist/p2pa').mkdir(parents=True)
for module in ['ChannelOneA.exe', 'NoRelay.dll']:
    shutil.copyfile(root / module, work / 'dist/p2pa' / module)
shutil.copytree('native', work / 'native')
shutil.copyfile('src/p2pa.rs', work / 'src/p2pa.rs')
(work / 'Cargo.toml').write_text("""
[package]
name = "startup-check"
version = "0.1.0"
edition = "2021"

[dependencies]
sha2 = "0.10"
hex = "0.4"
rand = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
""")
(work / 'src/main.rs').write_text("""
#![allow(dead_code)]
mod easylive {
    pub struct Country { pub abbr: String, pub api_domain: String }
    pub fn load_countries() -> Vec<Country> { panic!("Unexpected sign-in") }
}
mod p2pa;
fn main() -> Result<(), String> {
    p2pa::Client::check_startup()?;
    println!("PASS Rust direct-only player startup before sign-in");
    Ok(())
}
""")
subprocess.run(['cargo', 'build', '--quiet'], cwd=work, check=True)
out = work / 'target/debug'
with zipfile.ZipFile('ChannelOne-Windows-x64.zip') as z:
    for line in Path('native/easy7.sha256').read_text().splitlines():
        sha, name = line.split('  ')
        if name.lower() != 'lvrtmp.dll':
            z.extract('p2pa/' + name, out)
temp = work / 'test directory'
temp.mkdir()
for _ in range(2):
    subprocess.run([out / 'startup-check.exe'], env=dict(os.environ, TEMP=str(temp), TMP=str(temp)),
                   timeout=40, check=True)
    assert not list(temp.glob('ChannelOne-*')), 'Worker did not remove its temporary profile'
    print('PASS Rust worker cleanup')
