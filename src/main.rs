use actix_web::{ post, web, App,  HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;


struct LiquidityPool {
    gold: u64,
    money: u64,
}

static LP: Mutex<LiquidityPool> = Mutex::new(LiquidityPool {
    gold: 10,
    money: 20_00_000
});

static CONSTANT: u64 = 10 * 20_00_000;



#[derive(Deserialize)]
struct UserRequest {
    coin: u8
}


#[derive(Serialize)]
struct UserResponse {
    message: String,
    pool: String
}


#[post("/buy")]
async fn buy_item(inp: web::Json<UserRequest>) -> impl Responder {

    let mut rs: u64 = 0;
    for _ in 1..=inp.coin {
        let mut pool: std::sync::MutexGuard<'_, LiquidityPool> = LP.lock().unwrap();
        rs += pool.money / pool.gold;
        pool.gold = pool.gold - 1;
        pool.money = CONSTANT / pool.gold;
    };
    let pool = LP.lock().unwrap();
    let response = UserResponse {
        message: format!("you buy {} coins in rupees {}", inp.coin, rs),
        pool: format!("Pool has {} coins and {} rupees", pool.gold, pool.money)
    };
    
    web::Json(response)
}


#[post("/sell")]
async fn sell_item(inp: web::Json<UserRequest>) -> impl Responder {

    let mut rs = 0;
    for _ in 1..=inp.coin {
        let mut pool = LP.lock().unwrap();

        rs += pool.money / pool.gold;
        pool.gold = pool.gold + 1;
        pool.money = CONSTANT / pool.gold;
    };

    let pool = LP.lock().unwrap();

    let response = UserResponse {
        message : format!("You sell {} coins in rupees {}", inp.coin, rs),
        pool: format!("Pool has {} coins and {} rupees", pool.gold, pool.money)
    };

    web::Json(response)

}


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server is starting at port 3000");

    HttpServer::new(|| {
        App::new().service(buy_item).service(sell_item)
    }).bind(("127.0.0.1", 3000))?.run().await
}