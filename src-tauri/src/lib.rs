// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use tauri_plugin_http::reqwest; 

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_any_data() -> String {
    // This function is a placeholder for any data retrieval logic.
    // It can be replaced with actual data fetching logic as needed.
    "Dies sind einige Daten aus Rust!".to_string()
}

#[tauri::command]
async fn fetch_hung_data() -> serde_json::Value { 
    // let res = reqwest::get("http://my.api.host/data.json").await.unwrap();
    // println!("{:?}", res.status()); // e.g. 200
    // println!("{:?}", res.text().await); // e.g Ok("{ Content }")
    let url = "https://stag-api.bedandworkspace.com/api/v1/bw/properties";

    let client = reqwest::Client::new();
    let response = client.get(url)
        .send()
        .await;

    let resp = response.unwrap();
    let body = resp.text().await.unwrap();
    let results: serde_json::Value = serde_json::from_str(&body).unwrap();

    // let message: String = results["message"].as_str().unwrap().to_string();

    // dbg!(&results);
    return results;
    // println!("{:?}", &message);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![fetch_hung_data, get_any_data, greet]) 
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
