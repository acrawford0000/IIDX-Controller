use crate::input::Shared;
use std::{io::Write, thread, time::Duration};
use tiny_http::{Header, Response, Server};
pub const URL: &str = "http://127.0.0.1:27879/";
pub fn start(shared: Shared, pngs: Vec<Vec<u8>>) -> bool {
    let Ok(server) = Server::http("127.0.0.1:27879") else {
        return false;
    };
    use base64::{Engine, engine::general_purpose::STANDARD};
    let assets: Vec<_> = pngs.iter().map(|bytes| STANDARD.encode(bytes)).collect();
    let page =
        include_str!("obs.html").replace("SPRITES", &serde_json::to_string(&assets).unwrap());
    thread::spawn(move || {
        for req in server.incoming_requests() {
            if !req
                .headers()
                .iter()
                .any(|h| h.field.equiv("Host") && h.value.as_str() == "127.0.0.1:27879")
            {
                let _ = req.respond(Response::empty(403));
                continue;
            }
            match req.url() {
                "/" => {
                    let _ = req.respond(Response::from_string(page.clone()).with_header(
                        Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap(),
                    ));
                }
                "/events" | "/events/v2" => {
                    let with_background = req.url() == "/events/v2";
                    let state = shared.clone();
                    thread::spawn(move || {
                        let mut out = req.into_writer();
                        if write!(out,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n").is_err(){return;}
                        loop {
                            let data = {
                                let s = state.lock().unwrap();
                                if with_background {
                                    serde_json::to_string(&(s.cfg.background(), &s.frame))
                                } else {
                                    serde_json::to_string(&s.frame)
                                }
                            }
                            .unwrap();
                            if write!(out, "data: {data}\n\n")
                                .and_then(|_| out.flush())
                                .is_err()
                            {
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
    true
}
