use std::time::{Duration, Instant};

use async_stack::{
    Runtime,
    net::{TcpListener, TcpStream},
    time::{sleep, timeout},
};

#[test]
fn sleeps_run_concurrently() {
    let rt = Runtime::new().unwrap();
    let start = Instant::now();
    rt.block_on(async {
        let handles: Vec<_> = (0..10)
            .map(|_| rt.spawn(sleep(rt.reactor(), Duration::from_millis(100))))
            .collect();
        for handle in handles {
            handle.await;
        }
    })
    .unwrap();
    assert!(start.elapsed() < Duration::from_millis(500));
}

#[test]
fn timeout_cancels_slow_future() {
    let rt = Runtime::new().unwrap();
    let out = rt
        .block_on(timeout(
            rt.reactor(),
            Duration::from_millis(20),
            sleep(rt.reactor(), Duration::from_secs(60)),
        ))
        .unwrap();
    assert!(out.is_none());
}

#[test]
fn large_transfer_needs_many_wakeups() {
    const SIZE: usize = 8 * 1024 * 1024;
    let rt = Runtime::new().unwrap();
    let received = rt
        .block_on(async {
            let mut listener =
                TcpListener::bind(rt.reactor(), "127.0.0.1:0".parse().unwrap()).unwrap();
            let addr = listener.local_addr().unwrap();
            let reader = rt.spawn(async move {
                let mut stream = listener.accept().await.unwrap();
                let mut buf = vec![0u8; 4096];
                let mut total = 0;
                loop {
                    match stream.read(&mut buf).await.unwrap() {
                        0 => return total,
                        n => total += n,
                    }
                }
            });
            let mut stream = TcpStream::connect(rt.reactor(), addr).await.unwrap();
            stream.write_all(&vec![7u8; SIZE]).await.unwrap();
            drop(stream);
            reader.await
        })
        .unwrap();
    assert_eq!(received, SIZE);
}
