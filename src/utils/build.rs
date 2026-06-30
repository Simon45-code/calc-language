use std::io::Write;
use std::process::{Command, Stdio};
use tempfile::Builder;

pub fn compile_runtime(filename: &str) -> std::io::Result<Vec<u8>> {
    let child = Command::new("clang")
        .args([filename, "-c", "-o", "-"])
        .stdout(Stdio::piped())
        .spawn()?;
    let output = child.wait_with_output()?;
    Ok(output.stdout)
}

pub fn compile_ir(ir: &str) -> std::io::Result<Vec<u8>> {
    let mut child = Command::new("clang")
        .args(["-x", "ir", "-", "-c", "-o", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    {
        let mut stdin = child.stdin.take().expect("stdin is piped");
        stdin.write_all(ir.as_bytes())?;
    }
    Ok(child.wait_with_output()?.stdout)
}

pub fn link_objects(objects: Vec<Vec<u8>>, out: &str) -> std::io::Result<bool> {
    let mut tmp_files = Vec::new();
    let mut paths = Vec::new();

    for obj in &objects {
        let mut tmp = Builder::new().suffix(".o").tempfile()?;
        tmp.write_all(obj)?;
        tmp.flush()?;
        paths.push(tmp.path().to_owned());
        tmp_files.push(tmp);
    }

    let status = Command::new("clang")
        .args(&paths)
        .args(["-o", out])
        .status()?;

    Ok(status.success())
}