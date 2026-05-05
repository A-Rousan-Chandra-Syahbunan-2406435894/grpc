pub mod services {
    tonic::include_proto!("services");
}


use tonic::transport::Channel;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio::io::{self, AsyncBufReadExt};
// 
use services::{
    // Payment
    payment_service_client::PaymentServiceClient, PaymentRequest,
    // Transaction
    transaction_service_client::TransactionServiceClient, TransactionRequest,

    chat_service_client::ChatServiceClient, ChatMessage,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    println!("--- MENGIRIM REQUEST PAYMENT ---");
    let mut payment_client = PaymentServiceClient::connect("http://[::1]:50051").await?;
    let payment_req = tonic::Request::new(PaymentRequest {
        user_id: "user_123".to_string(),
        amount: 100.0,
    });
    let payment_res = payment_client.process_payment(payment_req).await?;
    println!("RESPONSE={:?}", payment_res.into_inner());



    println!("\n--- MENGIRIM REQUEST TRANSACTION HISTORY ---");
    let mut transaction_client = TransactionServiceClient::connect("http://[::1]:50051").await?;
    let trans_req = tonic::Request::new(TransactionRequest {
        user_id: "user_123".to_string(),
    });
    let mut stream = transaction_client.get_transaction_history(trans_req).await?.into_inner();
    while let Some(transaction) = stream.message().await? {
        println!("Transaction: {:?}", transaction);
    }



    println!("\n--- MEMULAI SESI CHAT DENGAN CS VIRTUAL ---");
    println!("(Ketik pesanmu di bawah dan tekan Enter. Tekan Ctrl+C untuk keluar)\n");


    let channel = Channel::from_static("http://[::1]:50051").connect().await?;
    let mut chat_client = ChatServiceClient::new(channel);

  
    let (tx, rx) = mpsc::channel(32);


    tokio::spawn(async move {
        let stdin = io::stdin();
        let mut reader = io::BufReader::new(stdin).lines();

        while let Ok(Some(line)) = reader.next_line().await {
            if line.trim().is_empty() {
                continue; // Abaikan kalau cuma enter kosong
            }
            let message = ChatMessage {
                user_id: "user_123".to_string(),
                message: line,
            };
            if tx.send(message).await.is_err() {
                eprintln!("Failed to send message to server.");
                break;
            }
        }
    });


    let request = tonic::Request::new(ReceiverStream::new(rx));
    let mut response_stream = chat_client.chat(request).await?.into_inner();

 
    while let Some(response) = response_stream.message().await? {
        println!("Server says: {:?}", response);
    }
    // =====================================================================

    Ok(())
}