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
use axum::Router;

pub struct Route<T: Template> {
    pub path: String,
    pub template: T,
}

pub struct Fire {
    pub router: Router,
    pub addr: String,
    pub listener: tokio::net::TcpListener
}

impl Fire {
    pub async fn new(addr: String) -> Fire {
        let router = Router::new();
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

        Fire {
            router,
            addr,
            listener
        }
    }

    pub async fn run(self) {
        axum::serve(self.listener, self.router).await.unwrap();
    }
}
pub trait Template {
    fn hydrate(&self)               -> String           ; // Take the values of a struct and fill html with them
}


pub struct _404 {
    text: String
}

impl Template for _404 {
    fn hydrate(&self) -> String {
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\"><title>404</title></head><body>".to_owned() + self.text.as_str() + "</body></html>"
    }
}

pub struct _500 {
    text: String
}

impl Template for _500 {
    fn hydrate(&self) -> String {
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\"><title>404</title></head><body>".to_owned() + self.text.as_str() + "</body></html>"
    }
}

#[macro_export]
macro_rules! log {
    ( $( $t:tt )* ) => {
        println!( $( $t )* );
    }
}
