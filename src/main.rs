use tokio::{net::TcpStream, io::AsyncWriteExt, time::{sleep, Duration}};
use nokhwa::{
    Camera,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType},
    pixel_format::RgbFormat
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let index = CameraIndex::Index(0);
    let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
    let mut camera = Camera::new(index, requested)?;
    camera.open_stream()?;

    loop {
        let mut stream = TcpStream::connect("127.0.0.1:8080").await?;

        let frame = camera.frame()?;
        let raw = frame.buffer();

        // Send frame size first
        let size = (raw.len() as u32).to_be_bytes();
        stream.write_all(&size).await?;
        stream.write_all(raw).await?;

        println!("Sent frame: {} bytes", raw.len());
        sleep(Duration::from_secs(2)).await;
    }
}
