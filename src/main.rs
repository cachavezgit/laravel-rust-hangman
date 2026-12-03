use std::process::ExitCode;

use laravel::prelude::*;

mod game;
mod http;
mod routes;

fn main() -> ExitCode {
    Application::configure()
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .run()
}
