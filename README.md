# ShujaaPay Rust SDK

Official Rust SDK for the ShujaaPay B2B payments API.

## Usage

```rust
use shujaapay_sdk::Client;

#[tokio::main]
async fn main() {
    let client = Client::new("sk_live_...".to_string());
    let res = client.create_checkout_session(45.0, "USD", "alice@example.com", "https://yourshop.com/callback").await;
    println!("{:?}", res);
}
```
