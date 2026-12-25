use super::*;

#[test]
fn both_peers_derive_same_key_and_round_trip_secrets() {
    let prompter = GcrSecretExchange::generate();
    let daemon = GcrSecretExchange::generate();

    let prompter_key = prompter.transport_key(&daemon.public_message()).unwrap();
    let daemon_key = daemon.transport_key(&prompter.public_message()).unwrap();
    assert_eq!(*prompter_key, *daemon_key);

    for sample in [
        "",
        "a",
        "hunter2",
        "exactly-16-bytes",
        "a-much-longer-passphrase-with-unicode-🔐-chars",
    ] {
        let secret = SecretString::new(sample);
        let msg = prompter.encrypted_message(&prompter_key, &secret).unwrap();
        let decrypted = GcrSecretExchange::decrypt_message(&daemon_key, &msg).unwrap();
        assert_eq!(decrypted.expose(), sample);
    }
}

#[test]
fn decrypts_oo7_known_answer_test_vector() {
    // Wire compatibility vector from linux-credentials/oo7 server/src/gnome/secret_exchange.rs
    let exchange = "[sx-aes-1]\n\
public=/V6FpknNXlOGJwPqXtN0RaED2bS5JyYbftv7WbD0gWiVTMoNgxkAuOX2g+zUO/4TdfBJ6viPRcNdYV+KcxskGvhYouFXs+IgKqNO0MF0CNnWra1I6G56SM4Bgstkx9M5J+1f83l/BTAxlLsAppeLkqEEVSQoy9jXhPOrl5XlIzF2DvriYh+FInB7SFz4VzE3KVq40p7tA9+iAVQg1o9qkQHLazFb1DfbWRgvhDVhwNkk1fIlepIeM426gdmHIAxP\n\
secret=DBeLBvEgGuGygDm+XnkxyQ==\n\
iv=8e3N+gx553PgQlfTKRK3JA==";

    let aes_key: [u8; 16] = [
        204, 53, 139, 40, 55, 167, 183, 240, 191, 252, 186, 174, 28, 36, 229, 26,
    ];

    let decrypted = GcrSecretExchange::decrypt_message(&aes_key, exchange).unwrap();
    assert_eq!(decrypted.expose(), "password");
}

#[test]
fn rejects_missing_header_missing_key_and_trivial_public_values() {
    let prompter = GcrSecretExchange::generate();
    assert!(prompter.transport_key("public=AQ==\n").is_err());
    assert!(prompter.transport_key("[sx-aes-1]\n").is_err());
    // Public key == 1 must be rejected
    assert!(prompter.transport_key("[sx-aes-1]\npublic=AQ==\n").is_err());
    // Invalid base64 must be rejected
    assert!(
        prompter
            .transport_key("[sx-aes-1]\npublic=!!!invalid!!!\n")
            .is_err()
    );
}

#[test]
fn debug_redacts_private_key() {
    let exchange = GcrSecretExchange::generate();
    let dbg = format!("{exchange:?}");
    assert!(dbg.contains("[REDACTED]"));
}

#[test]
fn every_message_gets_a_fresh_iv() {
    let exchange = GcrSecretExchange::generate();
    let key = exchange
        .transport_key(&GcrSecretExchange::generate().public_message())
        .unwrap();
    let secret = SecretString::new("same secret".to_owned());
    let ivs: Vec<Vec<u8>> = (0..2)
        .map(|_| {
            let message = exchange.encrypted_message(&key, &secret).unwrap();
            extract_field(&message, "iv").unwrap()
        })
        .collect();
    assert_ne!(ivs[0], ivs[1]);
    assert!(ivs.iter().all(|iv| iv.len() == 16 && iv != &[0; 16]));
}
