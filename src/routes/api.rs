use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/litebucket-stats", async || {
        let dbs = laravel_rust_litebucket::all_open_dbs_stats();
        Json(json!({
            "bootId": crate::app::boot_id(),
            "durable": crate::app::litebucket_active(),
            "bucket": crate::app::bucket_label(),
            "dbs": dbs,
        }))
    });
}
