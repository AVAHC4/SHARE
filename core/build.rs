use std::io::Result;

fn main() -> Result<()> {
    prost_build::compile_protos(&["proto/swiftdrop.proto"], &["proto/"])?;
    Ok(())
}
