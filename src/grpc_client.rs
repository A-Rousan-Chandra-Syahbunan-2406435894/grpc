
pub mod services {
    tonic::include_proto!("services");
}

use services::{payment_service_client::PaymentServiceClient, PaymentRequest};


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Konek ke server yang jalan di port 50051
    let mut client = PaymentServiceClient::connect("http://[::1]:50051").await?;

    // Membuat request pembayaran
    let request = tonic::Request::new(PaymentRequest {
        user_id: "user_123".to_string(),
        amount: 100.0,
    });

    // Mengirim request ke server dan menunggu balasan
    let response = client.process_payment(request).await?;
    
    // Print balasan dari server
    println!("RESPONSE={:?}", response.into_inner());

    Ok(())
}