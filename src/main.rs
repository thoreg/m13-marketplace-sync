use anyhow::{Context, Result};
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use serde::Deserialize;
use dotenv::dotenv;
use std::env;

/// JSON for expected data
#[derive(Deserialize, Debug)]
struct Offer {
    shop_sku: String,
    total_price: f64,
    quantity: u32,
}

#[derive(Deserialize, Debug)]
struct OffersResponse {
    offers: Vec<Offer>,
}

#[tokio::main]
async fn main() -> Result<()> {

    // parse env file and grep access key
    dotenv().ok();
    let api_key = env::var("M13_GALERIA_API_KEY")
        .context("M13_GALERIA_API_KEY not set")?;

    // setup http client with headers
    let mut headers = HeaderMap::new();
    headers.insert(
        AUTHORIZATION, HeaderValue::from_str(&api_key).context("Invalid api key format")?,
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .context("failed to build http client")?;

    // initial request
    let offers_url = "https://galeria.mirakl.net/api/offers";
    let mut url = format!("{}?max=100&offset=0", offers_url);
    let mut total_count = 0;

    loop {

        let (offers_response, next_url) = fetch_offers(&client, &url).await?;

        print_offers(&offers_response.offers, total_count);
        total_count += offers_response.offers.len();

        // check if there is a next page
        match next_url {
            Some (next) => {
                println!("\n");
                url = next;
            },
            None => break,
        }
    }

    println!("\nTotal offers processed: {}", total_count);
    Ok(())  // 2check (()) => meaning: success but to return value (void) -> () is called "unit type"
}

// 2check usize vs u32
// usize depends on arch (can be 32bit or 64bit) vs u32 is always 32bit
fn print_offers(offers: &[Offer], start_idx: usize) {
    for (idx, offer) in offers.iter().enumerate() {
        println!(
            "[{:02}] {} {} {}",
            start_idx + idx,
            offer.shop_sku,
            offer.total_price,
            offer.quantity
        );
    }
}

async fn fetch_offers(client: &reqwest::Client, url: &str) -> Result<(OffersResponse, Option<String>)> {
    let response = client
        .get(url)
        .send()
        .await
        .context("Failed to send request")?; // 2check context() ?
        // is a method from the anyhow crate
        // catches error -> customized error message to make debugging easier ...

    // extract next url from response header
    let next_url = extract_next_link(&response);

    // parse the json response
    let offers_response: OffersResponse = response
        .json()
        .await
        .context("failed to parse json response")?;

    Ok((offers_response, next_url))
}

fn extract_next_link(response: &reqwest::Response) -> Option<String> {
    // 2check and_then
    // => method of Option and Result
    // executes only if a value is existent/found (Option::Some)
    // or if foo was successful (Result::Ok)
    response
        .headers()
        .get("link")
        .and_then(|value| value.to_str().ok())
        .and_then(|link_header| {
            // Parse link header format
            link_header
                .split(",")
                .find(|part| part.contains("rel=\"next\""))
                .and_then(|next_part| {
                    // Extract url from between < >
                    next_part
                        .split(';')
                        .next()
                        .map(|url| url.trim().trim_start_matches('<').trim_end_matches('>').to_string())
                })
        })
}
