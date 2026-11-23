//! WebSocket handler that streams a simulated launch to each connected client.

use crate::telemetry::{LAUNCH_SEQUENCE, generate_reading};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use std::time::{Duration, Instant};

/// Time between readings (10 Hz).
const TICK: Duration = Duration::from_millis(100);

pub async fn ws_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_websocket)
}

async fn handle_websocket(mut socket: WebSocket) {
    for (stage, duration) in LAUNCH_SEQUENCE {
        let start = Instant::now();

        while start.elapsed() < duration {
            // Generate a reading for this stage and serialize it to JSON.
            let reading = generate_reading(stage);
            let message = serde_json::to_string(&reading).unwrap();

            // Send it, and stop if the client disconnected.
            if socket.send(Message::Text(message.into())).await.is_err() {
                println!("Client disconnected");
                return;
            }

            tokio::time::sleep(TICK).await;
        }
    }
}
