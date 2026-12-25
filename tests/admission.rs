//! Exercise normal library admission outside the unit-test build.
#![cfg(feature = "default")]

#[test]
fn unsafe_configuration_is_refused_before_network_io() {
    let refusal = postgresql::Client::connect("invalid", "user", "orders", Some("fixture"), None)
        .expect_err("password");
    assert!(refusal.to_string().contains("verified TLS"));
}
