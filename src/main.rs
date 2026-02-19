use {
    actix_web::{
        App, HttpRequest, HttpServer, Responder,
        middleware::Logger,
        web::{self, Payload},
    },
    futures::StreamExt as _,
    log::LevelFilter,
    rustls::ServerConfig,
    rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
    std::{fs::File, io::BufReader},
};

async fn web_socket_handler(req: HttpRequest, body: Payload) -> actix_web::Result<impl Responder> {
    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, body)?;

    actix_web::rt::spawn(async move {
        log::info!("entering stream loop");
        while let Some(Ok(msg)) = msg_stream.next().await {
            use actix_ws::Message;

            log::info!("msg: {msg:?}");

            // NOTE: even though we never receive a Ping, this code
            // prevents session from dropping so that we'll get the
            // log line after the socket is closed, not simply when
            // the protocol is upgraded to a WebSocket.
            if let Message::Ping(bytes) = msg {
                let _ = session.pong(&bytes).await;
            }
        }
        log::info!("exited stream loop");
    });
    Ok(response)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::Builder::new()
        .filter_level(LevelFilter::Info)
        .target(env_logger::Target::Stdout)
        .init();

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::new(r#"%T %s %b "%r""#))
            .service(web::resource("/ws/").to(web_socket_handler))
    })
    .bind("0.0.0.0:80")?
    .bind_rustls_0_23(
        "0.0.0.0:443",
        rustls_config("localhost.crt", "localhost.key"),
    )?
    .run()
    .await
}

fn rustls_config(cert_path: &str, key_path: &str) -> rustls::ServerConfig {
    let config = ServerConfig::builder().with_no_client_auth();

    let key_file = &mut BufReader::new(File::open(key_path).unwrap());

    let cert_chain = CertificateDer::pem_file_iter(cert_path)
        .expect("couldn't open cert")
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let private_key = PrivateKeyDer::from_pem_reader(key_file).unwrap();

    config.with_single_cert(cert_chain, private_key).unwrap()
}
