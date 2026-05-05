Reflection: Rust gRPC Tutorial

1. Differences & Scenarios:
Unary: 1 Request, 1 Response. Cocok untuk operasi CRUD sederhana atau otentikasi.
Server Streaming: 1 Request, banyak Response (aliran data). Cocok untuk update harga saham atau feed berita secara real-time.
Bi-directional Streaming: Banyak Request, banyak Response. Cocok untuk aplikasi chat interaktif atau sistem gaming multiplayer di mana komunikasi terjadi terus-menerus.

2. Security Considerations:
Penerapan gRPC di Rust harus mempertimbangkan TLS/SSL (mTLS) untuk enkripsi data in-transit. Untuk otentikasi, kita bisa menggunakan Interceptor di Tonic untuk memeriksa token JWT di setiap request.

3. Challenges in Bi-directional Streaming:
Tantangan utamanya adalah manajemen state dan concurrency dalam thread async. Memastikan koneksi tidak hung atau deadlock saat client terputus secara mendadak memerlukan penanganan error yang rapi pada channel MPSC.

4. Advantages & Disadvantages of ReceiverStream:
Advantage: Memudahkan integrasi antara sistem channel async (tokio::sync::mpsc) dengan protokol stream gRPC.
Disadvantage: Menambah kompleksitas dalam manajemen memori dan buffer size, serta membutuhkan penanganan backpressure yang baik.

5. Structure for Maintainability:
Gunakan arsitektur Service-oriented. Pisahkan logika bisnis (misal: pemrosesan transaksi) ke dalam modul terpisah dari logika gRPC (MyTransactionService). Gunakan traits untuk mempermudah unit testing.

6. Complex Payment Logic:
Perlu penambahan database interaction (seperti SQLx), validasi transaksi, retry mechanism dengan exponential backoff, serta sistem logging/tracing (seperti tracing crate) untuk audit.

7. Impact on Distributed Systems:
gRPC meningkatkan interoperabilitas antar-layanan (polyglot) karena kontrak yang didefinisikan secara jelas melalui .proto, memastikan layanan berbasis bahasa berbeda dapat berkomunikasi dengan standar data yang sama.

8. HTTP/2 vs HTTP/1.1 (REST/WebSocket):
HTTP/2 mendukung multiplexing (banyak request di satu koneksi), header yang terkompresi (HPACK), dan streaming bawaan. Ini jauh lebih efisien dibanding HTTP/1.1 yang overhead-nya besar.

9. REST vs gRPC:
REST bersifat stateless dan berbasis teks (JSON), sehingga responsifitasnya rendah untuk komunikasi real-time. gRPC dengan streaming memungkinkan komunikasi dua arah yang jauh lebih efisien dan low-latency.

10. Schema-based vs Schema-less (JSON):
Protocol Buffers (schema-based) bersifat strongly-typed dan biner (compact), meminimalisir kesalahan data saat runtime dan lebih cepat dalam serialisasi dibanding JSON yang fleksibel tapi rentan terhadap ketidakkonsistenan data.




# Rust gRPC Tutorial

This project implements a gRPC service using Rust with `tonic` and `prost`. It covers Unary, Server Streaming, and Bi-directional Streaming patterns.

## How to Run

To run this gRPC project, you need to open two separate terminals in your IDE:

### 1. Terminal 1 (Start the Server)
Run the gRPC server by executing the following command:

cargo run --bin grpc-server

The server will start and listen on port 50051.

2. Terminal 2 (Start the Client)

After the server is up and running, open a new terminal and run the client:
code
Bash
cargo run --bin grpc-client

3. Interacting with the Service
   

The client will automatically trigger the Payment Service (Unary) and Transaction Service (Server Streaming).
Once it reaches the Chat Service (Bi-directional Streaming), you can type your messages directly into the client terminal and press Enter. You will see the server responding to your messages in real-time.

6. Shutting Down
To stop the server, go to Terminal 1 and press Ctrl + C.
