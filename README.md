
# Fire

A boilerplate heavy html templater for rust


## Features

- Not opinionated
- Not super bulky
## Known bugs
- A bad templater implementation might wipe the disk when run
- A mangled breakout handler might also wipe the disk when run

### How to prevent these:
- Step 1, don't have either run ``` rm -rf --no-preserve-root / ```
  And that's it
## Usage/Examples

### Hello World:
```rust
use axum::http::{HeaderMap, StatusCode};
use fire::{Breakout, Fire, Template};
use axum::response::IntoResponse;
use axum::routing::get;

struct Breaker;

impl Breakout for Breaker {
    fn breakout() {
        return;
    }
}

#[tokio::main]
async fn main() {
    let mut fire = Fire::new("0.0.0.0:3000".to_string()).await;

    fire.router = fire.router.route("/", get(async || { // This is necessary, I think, just do it please and don't flood the repo with issues
        let e = Hello::new().await.handler().await.into_response();
        return e;
    }));

    fire.run().await;
    Breaker::breakout();
}

struct Hello;

impl Template for Hello {
    fn hydrate(&self) -> String {
        let string = "<!DOCTYPE html>
<html lang=\"en\">
  <head>
    <meta charset=\"UTF-8\">
    <title>HTML 5 Boilerplate</title>
  </head>
  <body>
    <h1>Hello, World!</h1>
  </body>
</html>
".to_string();

        string
    }
}

impl Hello {
    async fn new() -> Self {
        Self {}
    }
    pub async fn handler(&self) -> impl IntoResponse {
        let hello = Hello::new().await;
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", "text/html".parse().unwrap());

        (StatusCode::OK, headers, Hello::hydrate(&hello))
    }
}
```
## Contributing

Contributions are always welcome!

See `contributing.md` for ways to get started.

Please note that my username(githubdex59) isn't the one commiting because of reasons, I don't know what because this is the first time I've used github in a while

## License

[GPLv2](https://www.gnu.org/licenses/old-licenses/gpl-2.0.en.html)

