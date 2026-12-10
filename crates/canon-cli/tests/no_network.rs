//! F3 and F8 of `canon-0-51-remote-mode`: no local-mode command needs the network. CI runs the workspace suite in a network
//! namespace of its own with only loopback up, then this test in the same namespace: it fails when the namespace had a
//! route out, so a green suite there is a suite that passed with the network shut off.

#[test]
#[ignore = "holds only inside CI's no-network step, which runs the workspace suite and then this test in one network namespace"]
fn remote_release051_35_the_local_mode_suite_runs_with_no_route_out() {
    let outside: std::net::SocketAddr = "192.0.2.1:443".parse().unwrap();
    let error = std::net::TcpStream::connect_timeout(&outside, std::time::Duration::from_secs(2))
        .expect_err("a connection out of the namespace");
    assert_eq!(
        error.kind(),
        std::io::ErrorKind::NetworkUnreachable,
        "the namespace has no route out: {error}"
    );
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("loopback is up");
    std::net::TcpStream::connect(listener.local_addr().unwrap()).expect("loopback answers");
}
