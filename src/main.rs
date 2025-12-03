use std::io::{self};
use undetected_chromedriver::chrome;

struct Data {
    url: String
}

#[tokio::main]
async fn main() {
    let mut input = String::new();
    let data = io::stdin().read_line(&mut input);

    let urldata = Data {
        url: input
    };
    downloader(urldata).await;
}

async fn downloader(data: Data) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let url = data.url;

    if !url.contains("bitview.net/watch?v=") {
        println!("Please put in a vaild url");
    } else {
        //cloudflare sec so idk girl
    }
    Ok(())
}