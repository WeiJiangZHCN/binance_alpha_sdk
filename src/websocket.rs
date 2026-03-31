pub struct BinanceWebsocket {
    base_url: String,
}

impl BinanceWebsocket {
    pub fn new(url:impl Into<String>) -> Self {
        BinanceWebsocket { base_url: url.into() }
    }
    //订阅
    pub fn subscribe(&self){

    }
    //取消订阅
}
