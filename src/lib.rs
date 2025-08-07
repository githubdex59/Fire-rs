/*
Copyright (C) 2025 Dexter Beazley

This program is free software; you can redistribute it and/or
modify it under the terms of the GNU General Public License
as published by the Free Software Foundation; either version 2
of the License, or (at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program; if not, see
<https://www.gnu.org/licenses/>.
*/

//!
//! Fire, the web framework that is blazingly fast...
//! at destroying your app and server!
//!
//! Jk jk, use it if you want, it's pretty bad 💀
//!
//! Basically it's a templater for rust, and I brought OOP into rust so you should know I'm insane and deprived of caffeine 💀
//!
//! # Features:
//! - Not opinionated
//! - Not bulky(unless your code is bulky)
//!
//! # Known bugs:
//! - A mangled templater might wipe the disk when run
//! - A mangled breakout handler might also wipe the disk when run
//!
//! # How to set up a project:
//! There's about sixty lines of boilerplate, a lot you can toss but still just copy paste this
//! ```
//! use axum::http::{HeaderMap, StatusCode};
//!use fire::{Breakout, Fire, Template};
//!use axum::response::IntoResponse;
//!use axum::routing::get;
//!
//!struct Breaker;
//!
//!impl Breakout for Breaker {
//!    fn breakout() {
//!        return;
//!    }
//!}
//!
//!#[tokio::main]
//!async fn main() {
//!    let mut fire = Fire::new("0.0.0.0:3000".to_string()).await;
//!
//!    fire.router = fire.router.route("/", get(async || { // This is necessary, I think, just do it please and don't flood the repo with issues
//!        let e = Hello::new().await.handler().await.into_response();
//!        return e;
//!    }));
//!
//!    fire.run().await;
//!    Breaker::breakout();
//!}
//!
//!struct Hello;
//!
//!impl Template for Hello {
//!    fn hydrate(&self) -> String {
//!        let string = "<!DOCTYPE html>
//!<html lang=\"en\">
//!  <head>
//!    <meta charset=\"UTF-8\">
//!    <title>HTML 5 Boilerplate</title>
//!    <head>
//!  <body>
//!    <h1>Hello, World!</h1>
//!  </body>
//!</html>
//!".to_string();
//!
//!        string
//!    }
//!}
//!
//!impl Hello {
//!    async fn new() -> Self {
//!        Self {}
//!    }
//!    pub async fn handler(&self) -> impl IntoResponse {
//!        let hello = Hello::new().await;
//!        let mut headers = HeaderMap::new();
//!        headers.insert("Content-Type", "text/html".parse().unwrap());
//!
//!        (StatusCode::OK, headers, Hello::hydrate(&hello))
//!    }
//! }
//! ```

// Imports the axum Router
use axum::Router;


///
/// The Route struct, use it if you want it's just a wrapper for a potential future function
///
///
/// It contains the path and templater for future purposes, in a future update I might add a
/// routing wrapper that uses this

pub struct Route<T: Template> {
    pub path: String,
    pub template: T,
}



///
/// Ah, the Fire struct.
/// This is the backbone of the ENTIRE FRAMEWORK so make sure yours is locked down
///
///
/// Well... Although it does have to be mutable(currently)
///
///
///
/// To add routes modify the router(mind-blowing I know 💀)
///
/// In the constructor set the address cause you will destroy your app if you don't
///
/// Just don't touch the listener
pub struct Fire {
    pub router: Router,
    pub addr: String,
    pub listener: tokio::net::TcpListener
}


///
/// The impl for Fire, the functions have more docs
///
impl Fire {

    ///
    /// The elusive rust constructor, it's in like everything
    ///
    /// It does the following:
    /// - initialize the router
    /// - bind the tcp port
    /// - return the finished global(which is Fire, maybe shoulda mentioned it earlier, don't use clone on this or I will find you and I will kill you)
    ///
    /// ```
    /// use fire::Fire;
    /// let fire = Fire::new("0.0.0.0:3000".to_string());
    /// ```
    ///
    pub async fn new(addr: String) -> Fire {
        let router = Router::new();
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

        Fire {
            router,
            addr,
            listener
        }
    }


    ///
    /// Just a wrapper for serving axum
    ///
    ///
    /// ```
    /// use fire::Fire;
    /// Fire::new("0.0.0.0:3000".to_string()).run();
    /// ```
    ///
    pub async fn run(self) {
        axum::serve(self.listener, self.router).await.unwrap();
    }
}


///
/// This is a small error handling measure, make a struct and attach this to it
///
/// Inside the breakout function you'll want to add code in the case the app stops serving
/// but doesn't close
///
/// Here's an example:
/// ```
/// use fire::{log, Breakout};
///
/// struct Breaker;
/// impl Breakout for Breaker {
///     fn breakout() {
///         log!("Error: Serving failed, exiting gracefully"); // This is a lie, looks more professional if you put it in
///         return;
///     }
/// }
/// ```
pub trait Breakout {
    fn breakout();
}



///
/// The big feature of the framework, this is the entire templater, yes
/// you heard it right, this puny thing is the templater
///
/// The hydrate function is meant to take in the struct's values and
/// fill a html template with them
///
/// See _404 or _500 for an example
pub trait Template {
    fn hydrate(&self)               -> String           ; // Take the values of a struct and fill html with them
}


///
/// An example of a page, for 404s
///
/// "Use my knowledge, I beg of you" - Emperor Palpatine in star wars
///
pub struct _404 {
    text: String
}

impl Template for _404 {
    ///
    /// Copy paste this if you want, I honestly don't care, it's FOSS so do whatever
    ///
    /// This is an example, a very bad one if I'm understating, of how to make a hydrater for a templated page
    ///
    fn hydrate(&self) -> String {
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\"><title>404</title></head><body>".to_owned() + self.text.as_str() + "</body></html>"
    }
}

///
/// An example of a page, for 500s
///
/// "Use my knowledge, I beg of you" - Emperor Palpatine in star wars
///
/// (Yes I ctrl+c ctrl+v-ed this, don't @ me)
///

pub struct _500 {
    text: String
}

impl Template for _500 {

    ///
    /// Copy paste this if you want, I honestly don't care, it's FOSS so do whatever
    ///
    /// This is an example, a very bad one if I'm understating, of how to make a hydrater for a templated page
    ///
    /// (Yes I ctrl+c ctrl+v-ed this again, don't @ me)
    fn hydrate(&self) -> String {
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\"><title>500</title></head><body>".to_owned() + self.text.as_str() + "</body></html>"
    }
}


///
/// A println wrapper if you use docker, might help an intern not get super confused on how to log stuff
///
#[macro_export]
macro_rules! log {
    ( $( $t:tt )* ) => {
        println!( $( $t )* );
    }
}
