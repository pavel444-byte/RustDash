mod accounts;
mod content;
mod db;
mod level_scores;
mod levels;
mod modern;
mod rewards;
mod social;
mod users;
mod wire;

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::{ConnectInfo, Request, State},
    http::{HeaderValue, StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
};
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::TokioExecutor,
};
use std::{
    env,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::Arc,
};
use wire::{Error, Form, Result};

const MAX_BODY: usize = 16 << 20;

struct App {
    database: db::Database,
    data: PathBuf,
    public_url: Option<String>,
    trusted_proxy: Option<IpAddr>,
    legacy: Option<Uri>,
    client: Client<HttpConnector, Body>,
    auth: accounts::AuthCache,
}

struct Call {
    form: Form,
    peer: IpAddr,
}

fn setting(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let data = PathBuf::from(setting("GDPS_DATA_DIR").unwrap_or_else(|| "data".into()));
    let workers = setting("GDPS_WORKERS")
        .map(|v| v.parse::<usize>())
        .transpose()?
        .unwrap_or(4);
    if !(1..=32).contains(&workers) {
        return Err("GDPS_WORKERS must be between 1 and 32".into());
    }
    let database = db::Database::open(&data, workers)?;
    let public_url = setting("GDPS_PUBLIC_URL")
        .or_else(|| setting("RAILWAY_PUBLIC_DOMAIN").map(|host| format!("https://{host}/database")))
        .map(|v| validate_url(&v, true))
        .transpose()?;
    let legacy = setting("GDPS_LEGACY_URL")
        .map(|v| validate_url(&v, false))
        .transpose()?
        .map(|v| v.parse::<Uri>())
        .transpose()?;
    let app = Arc::new(App {
        database,
        data,
        public_url,
        legacy,
        trusted_proxy: setting("GDPS_TRUSTED_PROXY")
            .map(|v| v.parse())
            .transpose()?,
        client: Client::builder(TokioExecutor::new()).build_http(),
        auth: accounts::AuthCache::new(setting("GDPS_AUTH_CACHE").as_deref() != Some("0")),
    });

    let mut args = env::args().skip(1);
    if let Some(command) = args.next() {
        return content::operator(&app, &command, &args.collect::<Vec<_>>()).await;
    }

    let bind = setting("GDPS_LISTEN")
        .unwrap_or_else(|| format!("0.0.0.0:{}", setting("PORT").as_deref().unwrap_or("8080")));
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    eprintln!("RustDash listening on {}", listener.local_addr()?);
    axum::serve(
        listener,
        Router::new()
            .fallback(serve)
            .with_state(app)
            .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

fn validate_url(input: &str, api: bool) -> std::result::Result<String, Box<dyn std::error::Error>> {
    let uri: Uri = input.parse()?;
    if !matches!(
        (uri.scheme_str(), api),
        (Some("http"), _) | (Some("https"), true)
    ) || uri.authority().is_none_or(|a| a.as_str().contains('@'))
        || uri.query().is_some()
        || (!api && uri.path() != "/")
    {
        return Err(format!(
            "invalid URL in {}",
            if api {
                "GDPS_PUBLIC_URL"
            } else {
                "GDPS_LEGACY_URL"
            }
        )
        .into());
    }
    Ok(input.trim_end_matches('/').to_owned())
}

async fn serve(
    State(app): State<Arc<App>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
) -> Response {
    let path = request.uri().path().to_owned();
    if path == "/healthz" {
        return match app
            .database
            .run(|db| {
                Ok(db.query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name='accounts'",
                    [],
                    |r| r.get::<_, i64>(0),
                )? == 1)
            })
            .await
        {
            Ok(true) => (StatusCode::OK, "ok\n").into_response(),
            _ => (StatusCode::SERVICE_UNAVAILABLE, "unavailable\n").into_response(),
        };
    }
    let real_ip = if app.trusted_proxy == Some(peer.ip()) {
        request
            .headers()
            .get("x-real-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .unwrap_or(peer.ip())
    } else {
        peer.ip()
    };
    let (endpoint, prefixed) = path
        .strip_prefix("/database/")
        .map_or((path.trim_start_matches('/'), false), |p| (p, true));

    if endpoint.starts_with("tools/cron/") || endpoint.starts_with("tools/cleanup/") {
        return legacy_or_status(&app, request, real_ip, StatusCode::UNAUTHORIZED).await;
    }
    if (endpoint.is_empty() || endpoint == "dashboard/") && app.legacy.is_none() {
        return Html(include_str!("home.html")).into_response();
    }
    if endpoint == "tools/account/registerAccount.php" && request.method() == "GET" {
        return Html(include_str!("register.html")).into_response();
    }

    let origin = request
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<axum::http::uri::Authority>().ok())
        .filter(|v| !v.as_str().contains('@'))
        .map_or_else(|| format!("http://{peer}"), |host| format!("http://{host}"));

    if endpoint == "getAccountURL.php" {
        return app
            .public_url
            .clone()
            .unwrap_or_else(|| {
                if prefixed {
                    format!("{origin}/database")
                } else {
                    origin
                }
            })
            .into_response();
    }
    if endpoint == "getCustomContentURL.php" {
        return "https://geometrydashfiles.b-cdn.net/".into_response();
    }

    if !is_native(endpoint) {
        return if may_forward(endpoint) {
            legacy_or_status(&app, request, real_ip, StatusCode::NOT_FOUND).await
        } else {
            StatusCode::NOT_FOUND.into_response()
        };
    }

    let (parts, body) = request.into_parts();
    let body = match to_bytes(body, MAX_BODY).await {
        Ok(body) => body,
        Err(_) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
    };
    let fields = if parts.method == axum::http::Method::GET {
        parts.uri.query().unwrap_or_default().as_bytes()
    } else {
        &body
    };
    let call = Call {
        form: Form::parse(fields),
        peer: real_ip,
    };
    let route = endpoint.to_owned();
    let route_app = Arc::clone(&app);
    match app
        .database
        .run(move |db| dispatch(&route_app, db, &route, &call))
        .await
    {
        Ok(body) => body.into_response(),
        Err(Error::Protocol(code)) => code.into_response(),
        Err(error) => {
            eprintln!("{endpoint}: {error}");
            (StatusCode::INTERNAL_SERVER_ERROR, "-1").into_response()
        }
    }
}

fn may_forward(path: &str) -> bool {
    path.is_empty()
        || ((path.starts_with("dashboard/")
            || path.starts_with("tools/")
            || path.starts_with("accounts/")
            || !path.contains('/'))
            && !path.split('/').any(|segment| segment.starts_with('.')))
}

async fn legacy_or_status(
    app: &App,
    request: Request,
    peer: IpAddr,
    status: StatusCode,
) -> Response {
    let Some(legacy) = &app.legacy else {
        return status.into_response();
    };
    let (mut parts, body) = request.into_parts();
    let endpoint = parts
        .uri
        .path_and_query()
        .map_or("/", |p| p.as_str())
        .to_owned();
    let Ok(target) = format!("{legacy}{endpoint}").parse::<Uri>() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let body = match to_bytes(body, MAX_BODY).await {
        Ok(body) => body,
        Err(_) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
    };
    parts.uri = target;
    for name in [
        "connection",
        "transfer-encoding",
        "upgrade",
        "proxy-connection",
        "te",
        "trailer",
        "x-forwarded-for",
        "x-real-ip",
    ] {
        parts.headers.remove(name);
    }
    if let Ok(value) = HeaderValue::from_str(&peer.to_string()) {
        parts.headers.insert("x-real-ip", value);
    }
    match tokio::time::timeout(
        std::time::Duration::from_secs(30),
        app.client
            .request(Request::from_parts(parts, Body::from(body))),
    )
    .await
    {
        Ok(Ok(mut response)) => {
            response.headers_mut().remove(header::CONNECTION);
            response.map(Body::new)
        }
        _ => StatusCode::BAD_GATEWAY.into_response(),
    }
}

macro_rules! routes {
    ($($name:literal $(| $alias:literal)* => $handler:path),+ $(,)?) => {
        fn is_native(route: &str) -> bool { matches!(route, $($name $(| $alias)*)|+) }
        fn dispatch(app: &App, db: &mut rusqlite::Connection, route: &str, call: &Call) -> Result<String> {
            match route {
                $($name $(| $alias)* => $handler(app, db, call),)+
                _ => Err(wire::FAIL),
            }
        }
    };
}

routes! {
    "accounts/openedRegister.php" | "openedRegister.php" => accounts::open_register,
    "accounts/registerGJAccount.php" | "tools/account/registerAccount.php" => accounts::register,
    "accounts/loginGJAccount.php" => accounts::login,
    "accounts/backupGJAccountNew.php" | "accounts/backupGJAccount.php" => accounts::backup,
    "accounts/syncGJAccountNew.php" | "accounts/syncGJAccount.php" | "accounts/syncGJAccount20.php" => accounts::sync,
    "updateGJAccSettings20.php" => users::settings,
    "updateGJUserScore22.php" | "updateGJUserScore21.php" | "updateGJUserScore20.php" => users::update_score,
    "getGJUsers20.php" => users::search,
    "getGJUserInfo20.php" => users::profile,
    "getGJScores20.php" => users::scores,
    "uploadGJLevel21.php" | "uploadGJLevel20.php" => levels::upload,
    "getGJLevels21.php" | "getGJLevels20.php" => levels::search,
    "downloadGJLevel22.php" | "downloadGJLevel21.php" | "downloadGJLevel20.php" => levels::download,
    "deleteGJLevelUser20.php" => levels::delete,
    "updateGJDesc20.php" => levels::description,
    "getGJDailyLevel.php" => levels::timely,
    "getGJLevelScores211.php" | "getGJLevelScores.php" => level_scores::classic,
    "getGJLevelScoresPlat.php" => level_scores::platformer,
    "reportGJLevel.php" => levels::report,
    "rateGJStars211.php" | "rateGJStars20.php" => levels::rate_stars,
    "rateGJDemon21.php" => levels::rate_demon,
    "suggestGJStars20.php" => levels::suggest,
    "requestUserAccess.php" => levels::access,
    "getGJGauntlets21.php" | "getGJGauntlets.php" => content::gauntlets,
    "getGJMapPacks21.php" | "getGJMapPacks20.php" => content::packs,
    "uploadGJLevelList.php" => content::upload_list,
    "getGJLevelLists.php" => content::lists,
    "deleteGJLevelList.php" => content::delete_list,
    "getGJSongInfo.php" => content::song,
    "getGJTopArtists.php" => content::artists,
    "getGJSongUsage.php" => modern::song_usage,
    "uploadGJComment21.php" | "uploadGJComment20.php" => social::post_comment,
    "getGJComments21.php" | "getGJComments20.php" => social::comments,
    "getGJCommentHistory.php" => social::comment_history,
    "deleteGJComment20.php" => social::delete_comment,
    "uploadGJAccComment20.php" => social::post_account_comment,
    "getGJAccountComments20.php" => social::account_comments,
    "deleteGJAccComment20.php" => social::delete_account_comment,
    "likeGJItem211.php" | "likeGJItem21.php" | "likeGJItem20.php" => social::vote,
    "uploadFriendRequest20.php" => social::friend_request,
    "getGJFriendRequests20.php" => social::friend_requests,
    "acceptGJFriendRequest20.php" => social::accept_friend,
    "deleteGJFriendRequests20.php" => social::delete_friend_request,
    "readGJFriendRequest20.php" => social::read_friend_request,
    "removeGJFriend20.php" => social::remove_friend,
    "getGJUserList20.php" => social::user_list,
    "blockGJUser20.php" => social::block,
    "unblockGJUser20.php" => social::unblock,
    "uploadGJMessage20.php" => social::send_message,
    "getGJMessages20.php" => social::messages,
    "downloadGJMessage20.php" => social::download_message,
    "deleteGJMessages20.php" => social::delete_messages,
    "getGJChallenges.php" => rewards::quests,
    "getGJRewards.php" => rewards::chests,
    "followGJUser.php" => modern::follow,
    "unfollowGJUser.php" => modern::unfollow,
    "getGJFollowing.php" => modern::following,
    "syncGJFollowing.php" => modern::sync_following,
    "muteGJUser.php" => modern::mute,
    "getGJNotifications.php" => modern::notifications,
    "reportGJContent.php" => modern::report_content,
    "getGJContentStatus.php" => modern::status,
}
