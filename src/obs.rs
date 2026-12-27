use crate::input::Shared;
use std::{io::Write, thread, time::Duration};
use tiny_http::{Header, Response, Server};
pub fn start(shared: Shared) -> Option<String> {
    let port = std::env::var("PAWDECK_OBS_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(27879);
    let server = Server::http(("127.0.0.1", port)).ok()?;
    let host = server.server_addr().to_string();
    let url = format!("http://{host}/");
    const PAGE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/obs.html"));
    thread::spawn(move || {
        for req in server.incoming_requests() {
            if !req
                .headers()
                .iter()
                .any(|h| h.field.equiv("Host") && h.value.as_str() == host)
            {
                let _ = req.respond(Response::empty(403));
                continue;
            }
            match req.url() {
                "/" => {
                    let _ = req.respond(
                        Response::empty(200)
                            .with_data(std::io::Cursor::new(PAGE), Some(PAGE.len()))
                            .with_header(
                                Header::from_bytes("Content-Type", "text/html; charset=utf-8")
                                    .unwrap(),
                            ),
                    );
                }
                "/events" | "/events/v2" => {
                    let with_background = req.url() == "/events/v2";
                    let state = shared.clone();
                    thread::spawn(move || {
                        let mut out = req.into_writer();
                        if write!(out,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n").is_err(){return;}
                        let mut data = Vec::with_capacity(1024);
                        loop {
                            let (color, frame) = {
                                let s = state.lock().expect("input state");
                                (s.cfg.background(), s.frame.clone())
                            };
                            data.clear();
                            data.extend_from_slice(b"data: ");
                            if with_background {
                                serde_json::to_writer(&mut data, &(color, &frame))
                            } else {
                                serde_json::to_writer(&mut data, &frame)
                            }
                            .expect("numeric frame fits byte vector");
                            data.extend_from_slice(b"\n\n");
                            if out.write_all(&data).and_then(|_| out.flush()).is_err() {
                                break;
                            }
                            thread::sleep(Duration::from_millis(16));
                        }
                    });
                }
                _ => {
                    let _ = req.respond(Response::empty(404));
                }
            }
        }
    });
    Some(url)
}
