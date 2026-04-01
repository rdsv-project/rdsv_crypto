use rustler::NifResult;

mod coconut;
mod zkp;
mod hashing;
mod kdf;
mod sphinx;

#[rustler::nif]
fn health_check() -> NifResult<String> {
    Ok("rdsv_crypto OK".to_string())
}

rustler::init!("Elixir.RdsvCrypto.Native");
