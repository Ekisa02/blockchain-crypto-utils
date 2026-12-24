use actix_web::{web, App, HttpServer, HttpResponse, Responder, post, get};
use serde::{Deserialize, Serialize};
use crate::keys;
use ed25519_dalek::{Signature, PublicKey};

#[derive(Serialize)]
struct KeyGenResp {
    mnemonic: String,
    public_key: String,
    address: String,
}

#[post("/v1/keygen")]
async fn keygen() -> impl Responder {
    let (mnemonic, seed) = keys::generate_mnemonic();
    let kp = keys::keypair_from_seed(&seed);
    let pubhex = keys::public_key_hex(&kp);
    let addr = keys::address_from_public(&kp.public.to_bytes());
    HttpResponse::Ok().json(KeyGenResp { mnemonic, public_key: pubhex, address: addr })
}

#[derive(Deserialize)]
struct SignReq {
    private_key: String,
    message: String,
}

#[derive(Serialize)]
struct SignResp {
    signature: String,
}

#[post("/v1/sign")]
async fn sign(req: web::Json<SignReq>) -> impl Responder {
    // private_key is hex of 32 bytes
    match hex::decode(&req.private_key) {
        Ok(pkbytes) => {
            if pkbytes.len() != 32 {
                return HttpResponse::BadRequest().body("private_key must be 32 bytes hex");
            }
            // Reconstruct secret -> keypair
            let kp = keys::keypair_from_seed(&pkbytes);
            let sig = keys::sign_message(&kp, req.message.as_bytes());
            HttpResponse::Ok().json(SignResp { signature: hex::encode(sig.to_bytes()) })
        }
        Err(_) => HttpResponse::BadRequest().body("invalid hex"),
    }
}

#[derive(Deserialize)]
struct VerifyReq {
    public_key: String,
    message: String,
    signature: String,
}

#[derive(Serialize)]
struct VerifyResp {
    valid: bool,
}

#[post("/v1/verify")]
async fn verify(req: web::Json<VerifyReq>) -> impl Responder {
    let pub_res = hex::decode(&req.public_key);
    let sig_res = hex::decode(&req.signature);
    if pub_res.is_err() || sig_res.is_err() { return HttpResponse::BadRequest().body("invalid hex"); }
    let pubbytes = pub_res.unwrap();
    let sigbytes = sig_res.unwrap();
    if pubbytes.len() != 32 || sigbytes.len() != 64 { return HttpResponse::BadRequest().body("invalid lengths"); }
    let pubk = match PublicKey::from_bytes(&pubbytes) { Ok(p) => p, Err(_) => return HttpResponse::BadRequest().body("invalid public key") };
    let sig = match Signature::from_bytes(&sigbytes) { Ok(s) => s, Err(_) => return HttpResponse::BadRequest().body("invalid signature") };
    let valid = keys::verify_signature(&pubk, req.message.as_bytes(), &sig);
    HttpResponse::Ok().json(VerifyResp { valid })
}

#[get("/v1/ping")]
async fn ping() -> impl Responder { HttpResponse::Ok().body("pong") }

pub async fn run_server(bind: &str) -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(keygen).service(sign).service(verify).service(ping))
        .bind(bind)?
        .run()
        .await
}
