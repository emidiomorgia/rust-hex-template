use testcontainers_modules::kafka::apache;
use testcontainers_modules::testcontainers::ImageExt;
use testcontainers_modules::testcontainers::runners::AsyncRunner;

use crate::common::keep_until_exit;

const START_ATTEMPTS: u32 = 3;

/// Il modulo legge la porta appena creato il container, e a volte Docker non l'ha ancora pubblicata
/// (`PortNotPublished`): in quel caso si riparte con un container nuovo.
pub async fn start_kafka() -> String {
    let mut attempt = 1;
    let container = loop {
        let started = apache::Kafka::default()
            .with_jvm_image()
            .with_tag("3.9.1")
            .start()
            .await;
        match started {
            Ok(container) => break container,
            Err(error) if attempt < START_ATTEMPTS => {
                eprintln!("Kafka non avviato (tentativo {attempt}): {error}");
                attempt += 1;
            }
            Err(error) => panic!("Kafka container: {error}"),
        }
    };
    let port = container
        .get_host_port_ipv4(apache::KAFKA_PORT)
        .await
        .expect("port");
    keep_until_exit(container);
    format!("127.0.0.1:{port}")
}
