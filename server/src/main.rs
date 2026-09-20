use axum::{
    Router,
    body::Bytes,
    extract::{Json, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use digest::SHA1_LENGTH;
use fetch::Fetcher;
use fetch::database::DatabaseFetcher;
use fetch::memcache::MemcachedFetcher;
use fetch::{transform_to_csv_analysis, transform_to_csv_list};
use params::*;
use sha1::{Digest, Sha1};
use sqlx::postgres::PgConnectOptions;
use std::{collections::HashMap, env, str::FromStr, sync::Arc};
use tokio::net::TcpListener;

mod data;
mod digest;
mod fetch;
mod params;

type FetcherArc = Arc<dyn Fetcher + Sync + Send>;
type ServerState = (FetcherArc, Arc<Vec<u32>>, String);

#[tokio::main]
async fn main() {
    let bind_addr = env::var("LISTEN_ADDRESS").unwrap_or("0.0.0.0:8048".to_owned());
    let db_cfg = {
        let db_url = env::var("DATABASE_URL");
        let mut c = if let Ok(u) = db_url {
            PgConnectOptions::from_str(&u).expect("DATABASE_URL not correctly formatted.")
        } else {
            PgConnectOptions::new()
        };
        if let Ok(user) = env::var("DATABASE_USER") {
            c = c.username(&user);
        }
        if let Ok(password) = env::var("DATABASE_PASSWORD") {
            c = c.password(&password);
        }
        if let Ok(host) = env::var("DATABASE_HOST") {
            c = c.host(&host);
        }
        if let Ok(name) = env::var("DATABASE_NAME") {
            c = c.database(&name);
        }
        c
    };
    let mc_url = env::var("MEMCACHED_URL");
    let exclude = env::var("EXCLUDE")
        .unwrap_or("".to_owned())
        .split(',')
        .filter(|str| !str.is_empty())
        .map(|str| {
            str.parse::<u32>()
                .unwrap_or_else(|_| panic!("Element in EXCLUDE has invalid level id: {str}"))
        })
        .collect::<Vec<_>>();
    let do_salt = !env::args().any(|arg| arg == "--no-salt");
    let gdps = env::var("ALLOWED_GDPS").unwrap_or("https://www.boomlings.com/database".to_owned());

    let fetcher: FetcherArc = {
        let db_fetcher = DatabaseFetcher::new(db_cfg, do_salt).await;
        if let Ok(mc_url) = mc_url {
            Arc::new(MemcachedFetcher::new(mc_url, db_fetcher))
        } else {
            Arc::new(db_fetcher)
        }
    };

    assert!(Sha1::output_size() == SHA1_LENGTH);

    let app = Router::new()
        .route("/", get(root))
        .route("/list", get(list))
        .route("/analysis", get(analysis))
        .route("/submit", post(submit))
        .with_state((fetcher, Arc::new(exclude), gdps));

    let listener = TcpListener::bind(bind_addr)
        .await
        .expect("Failed to bind the TCP listener. Is LISTEN_ADDRESS correctly formatted?");
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "This is the DeathMarkers Server!\n\
    If you're seeing this, the root path is not being shadowed by a reverse proxy \
    to serve some human-readable web page or redirect you elsewhere.\n\
    If you're the admin of this server, you should do that!"
}

async fn list(
    State((fetcher, _, allowed_gdps)): State<ServerState>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Result<Bytes, (StatusCode, String)> {
    if let Some(gdps) = headers.get("x-gdps") {
        if let Ok(gdps) = gdps.to_str() {
            if allowed_gdps != gdps {
                return Err(gdps_error(&allowed_gdps));
            }
        } else {
            return Err((
                StatusCode::BAD_REQUEST,
                "X-GDPS header contains invalid characters".to_owned(),
            ));
        }
    }
    match ListParams::parse_from_query(&params) {
        Err(msg) => Err((StatusCode::BAD_REQUEST, msg)),
        Ok(params) => match fetcher.fetch_list(&params).await {
            Ok(data) => Ok(match params.response {
                ResponseType::Binary => data,
                ResponseType::Csv => Bytes::from(transform_to_csv_list(&params, data)),
            }),
            Err(e) => {
                println!("Error during list: {e:?}");
                Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Retrieving Deaths failed. Try again.".to_owned(),
                ))
            }
        },
    }
}

async fn analysis(
    State((fetcher, _, allowed_gdps)): State<ServerState>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Result<Bytes, (StatusCode, String)> {
    if let Some(gdps) = headers.get("x-gdps") {
        if let Ok(gdps) = gdps.to_str() {
            if allowed_gdps != gdps {
                return Err(gdps_error(&allowed_gdps));
            }
        } else {
            return Err((
                StatusCode::BAD_REQUEST,
                "X-GDPS header contains invalid characters".to_owned(),
            ));
        }
    }
    match AnalysisParams::parse_from_query(&params) {
        Err(msg) => Err((StatusCode::BAD_REQUEST, msg)),
        Ok(params) => match fetcher.fetch_analysis(&params).await {
            Ok(data) => Ok(match params.response {
                ResponseType::Binary => data,
                ResponseType::Csv => Bytes::from(transform_to_csv_analysis(data)),
            }),
            Err(e) => {
                println!("Error during analysis: {e:?}");
                Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Retrieving Deaths failed. Try again.".to_owned(),
                ))
            }
        },
    }
}

async fn submit(
    State((fetcher, exclude, allowed_gdps)): State<ServerState>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<StatusCode, (StatusCode, String)> {
    if let Some(gdps) = headers.get("x-gdps") {
        if let Ok(gdps) = gdps.to_str() {
            if allowed_gdps != gdps {
                return Err(gdps_error(&allowed_gdps));
            }
        } else {
            return Err((
                StatusCode::BAD_REQUEST,
                "X-GDPS header contains invalid characters".to_owned(),
            ));
        }
    }
    match SubmissionPayload::parse(params, payload) {
        Err(msg) => Err((StatusCode::BAD_REQUEST, msg)),
        Ok(SubmissionPayload(metadata, deaths)) => {
            if exclude.contains(&metadata.level_id) {
                Ok(StatusCode::CREATED)
            } else {
                match fetcher.submit(metadata, deaths).await {
                    Err(e) => {
                        println!("Error during submission: {e:?}");
                        Err((
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "Error writing to the database. May be due to wrongly formatted input. \
                                Try again."
                                .to_owned(),
                        ))
                    }
                    Ok(_) => Ok(StatusCode::CREATED),
                }
            }
        }
    }
}

fn gdps_error(gdps: &str) -> (StatusCode, String) {
    (
        StatusCode::PRECONDITION_FAILED,
        format!(
            "You reported to be on a different GDPS than this server. To prevent collisions \
            across GDPS, this DeathMarkers server does not accept requests from any other \
            server than '{gdps}'. Please ask the operator of your GDPS to host a \
            DeathMarkers server specific to your GDPS."
        ),
    )
}
