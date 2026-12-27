#![recursion_limit = "512"]

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use atlas::app::shell;
    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list_with_ssg};

    let options = get_configuration(None).expect("leptos configuration").leptos_options;
    let page = {
        let options = options.clone();
        move || shell(options.clone())
    };
    let (routes, pages) = generate_route_list_with_ssg(page.clone());
    pages.generate(&options).await;
    // The site is a folder of files. The server below is only a local preview.
    if std::env::args().any(|a| a == "--export") {
        let file = std::path::Path::new(&*options.site_root).join(atlas::sheet::FILE);
        std::fs::write(file, atlas::sheet::csv(0..196)).expect("the table as a file");
        println!("static pages written to {}", options.site_root);
        return;
    }
    let addr = options.site_addr;
    let app = axum::Router::new()
        .leptos_routes(&options, routes, page)
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(options);
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("free port");
    println!("http://{addr}");
    axum::serve(listener, app.into_make_service()).await.expect("server");
}

#[cfg(not(feature = "ssr"))]
fn main() {}
