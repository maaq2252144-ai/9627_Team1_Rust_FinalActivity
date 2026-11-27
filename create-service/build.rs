fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=../proto/reservation.proto");
    tonic_build::compile_protos("../proto/reservation.proto")?;
    Ok(())
}
