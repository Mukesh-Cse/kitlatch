use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    response::Response,
};
use kitlatch::http::{MAX_BODY, router};
use serde_json::{Value, json};
use std::error::Error;
use tower::ServiceExt;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const ENDPOINT: &str = "/v1/assessments";
const CORRECTED: &str = include_str!("../fixtures/corrected.json");
const SWAPPED: &str = include_str!("../fixtures/swapped.json");

async fn send(data: impl Into<Body>, content_type: &str) -> TestResult<Response> {
    let request = Request::post(ENDPOINT)
        .header(header::CONTENT_TYPE, content_type)
        .body(data.into())?;
    Ok(router().oneshot(request).await?)
}

async fn check(data: impl Into<Body>, expected: StatusCode) -> TestResult<Value> {
    let response = send(data, "application/json").await?;
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), MAX_BODY).await?;
    let value = serde_json::from_slice(&bytes)?;
    assert_eq!(status, expected, "response was {value}");
    Ok(value)
}

#[tokio::test]
async fn swapped_bearings_preserve_the_count_but_hold_the_tray() -> TestResult {
    let body = check(SWAPPED, StatusCode::OK).await?;
    assert_eq!(body["outcome"], "hold");
    assert_eq!(
        body["counts"],
        json!({"matched":4,"mismatched":2,"uncertain":0})
    );
    assert_eq!(body["possible_swap"], json!(["A2", "B2"]));
    assert_eq!(
        body["slots"][1],
        json!({
            "slot":"A2", "expected":"6202-2RS", "observed":"6202-ZZ",
            "readings":["6202-ZZ","6202-ZZ","6202-ZZ"], "status":"mismatch"
        })
    );
    assert_eq!(body["slots"][4]["observed"], "6202-2RS");
    Ok(())
}

#[tokio::test]
async fn match_is_a_preview_without_confirmation_authority() -> TestResult {
    let body = check(CORRECTED, StatusCode::OK).await?;
    assert_eq!(body["outcome"], "matched");
    assert_eq!(
        body["counts"],
        json!({"matched":6,"mismatched":0,"uncertain":0})
    );
    assert!(body["possible_swap"].is_null());
    assert!(body.get("confirmed").is_none());
    let request = Request::post("/v1/kits/KT-1042/confirmation").body(Body::empty())?;
    assert_eq!(
        router().oneshot(request).await?.status(),
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[tokio::test]
async fn evidence_order_uses_addresses_not_array_offsets() -> TestResult {
    let mut input: Value = serde_json::from_str(SWAPPED)?;
    input["recipe"]
        .as_array_mut()
        .ok_or("missing recipe")?
        .reverse();
    input["frames"][0]
        .as_array_mut()
        .ok_or("missing frame")?
        .rotate_left(2);
    input["frames"][2]
        .as_array_mut()
        .ok_or("missing frame")?
        .swap(1, 4);
    let actual = check(input.to_string(), StatusCode::OK).await?;
    assert_eq!(actual, check(SWAPPED, StatusCode::OK).await?);
    Ok(())
}

#[tokio::test]
async fn two_matching_frames_cannot_overrule_missing_or_conflicting_evidence() -> TestResult {
    for (input, reason, middle) in [
        (
            include_str!("../fixtures/unreadable.json"),
            "unreadable",
            Value::Null,
        ),
        (
            include_str!("../fixtures/unstable.json"),
            "unstable",
            json!("6202-ZZ"),
        ),
    ] {
        let body = check(input, StatusCode::OK).await?;
        assert_eq!(body["outcome"], "hold");
        assert_eq!(
            body["counts"],
            json!({"matched":5,"mismatched":0,"uncertain":1})
        );
        assert_eq!(body["slots"][1]["status"], reason);
        assert!(body["slots"][1]["observed"].is_null());
        assert_eq!(body["slots"][1]["readings"][1], middle);
        assert!(body["possible_swap"].is_null());
    }
    Ok(())
}

#[tokio::test]
async fn empty_frame_keeps_all_pockets_uncertain() -> TestResult {
    let mut input: Value = serde_json::from_str(CORRECTED)?;
    input["frames"][0] = json!([]);
    let body = check(input.to_string(), StatusCode::OK).await?;
    assert_eq!(body["outcome"], "hold");
    assert_eq!(body["counts"]["uncertain"], 6);
    Ok(())
}

#[tokio::test]
async fn unrelated_errors_and_extra_uncertainty_suppress_the_swap_hint() -> TestResult {
    let mut wrong: Value = serde_json::from_str(SWAPPED)?;
    for frame in wrong["frames"].as_array_mut().ok_or("missing frames")? {
        frame[1]["sku"] = json!("OTHER");
    }
    let mut unclear: Value = serde_json::from_str(SWAPPED)?;
    unclear["frames"][1]
        .as_array_mut()
        .ok_or("missing frame")?
        .pop();
    for input in [wrong, unclear] {
        let body = check(input.to_string(), StatusCode::OK).await?;
        assert_eq!(body["outcome"], "hold");
        assert_eq!(body["counts"]["mismatched"], 2);
        assert!(body["possible_swap"].is_null());
    }
    Ok(())
}

#[tokio::test]
async fn the_same_sku_can_be_required_at_two_distinct_addresses() -> TestResult {
    let mut input: Value = serde_json::from_str(CORRECTED)?;
    input["recipe"][2]["sku"] = json!("CAP-35");
    for frame in input["frames"].as_array_mut().ok_or("missing frames")? {
        frame[2]["sku"] = json!("CAP-35");
    }
    assert_eq!(
        check(input.to_string(), StatusCode::OK).await?["outcome"],
        "matched"
    );
    Ok(())
}

#[tokio::test]
async fn duplicate_and_missing_recipe_slots_fail_with_specific_codes() -> TestResult {
    let mut input: Value = serde_json::from_str(CORRECTED)?;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    input["recipe"]
        .as_array_mut()
        .ok_or("missing recipe")?
        .pop();
    assert_eq!(
        check(input.to_string(), status).await?,
        json!({"code":"incomplete_recipe"})
    );
    input["recipe"][0]["slot"] = json!("A2");
    assert_eq!(
        check(input.to_string(), status).await?,
        json!({"code":"duplicate_recipe_slot","slot":"A2"})
    );
    Ok(())
}

#[tokio::test]
async fn duplicate_observations_are_rejected_even_when_the_values_agree() -> TestResult {
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    let input = include_str!("../fixtures/invalid-duplicate.json");
    let expected = json!({"code":"duplicate_frame_slot","slot":"A2","frame":3});
    assert_eq!(check(input, status).await?, expected);
    let mut repeated: Value = serde_json::from_str(input)?;
    repeated["frames"][2][4]["sku"] = json!("6202-2RS");
    assert_eq!(check(repeated.to_string(), status).await?, expected);
    Ok(())
}

#[tokio::test]
async fn reject_unsupported_shapes_and_never_echo_untrusted_strings() -> TestResult {
    let source: Value = serde_json::from_str(CORRECTED)?;
    for (path, replacement) in [
        ("/recipe/0/sku", json!("customer-sensitive")),
        ("/recipe/2/slot", json!("C1")),
        ("/frames", json!([[], []])),
        ("/frames", json!([[], [], [], []])),
        (
            "/frames/0/0",
            json!({"slot":"A1","sku":"CAP-35","score":0.99}),
        ),
        ("/frames/0/0", json!(["A1", "CAP-35"])),
        ("/frames/0/0/slot", json!({"A1":null})),
        ("/frames/0/0/sku", Value::Null),
        ("", json!([source["recipe"], source["frames"]])),
    ] {
        let mut input = source.clone();
        *input.pointer_mut(path).ok_or("invalid test pointer")? = replacement;
        let err = check(input.to_string(), StatusCode::UNPROCESSABLE_ENTITY).await?;
        assert_eq!(err, json!({"code":"invalid_input"}));
    }
    let mut extra = source;
    extra["outcome"] = json!("matched");
    assert_eq!(
        check(extra.to_string(), StatusCode::UNPROCESSABLE_ENTITY).await?["code"],
        "invalid_input"
    );
    Ok(())
}

#[tokio::test]
async fn enforce_content_type_syntax_and_body_limits() -> TestResult {
    let response = send(CORRECTED, "text/plain").await?;
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(
        check("{", StatusCode::BAD_REQUEST).await?["code"],
        "invalid_json"
    );
    let exactly = format!("{CORRECTED}{}", " ".repeat(MAX_BODY - CORRECTED.len()));
    check(exactly.clone(), StatusCode::OK).await?;
    assert_eq!(
        check(exactly + " ", StatusCode::PAYLOAD_TOO_LARGE).await?["code"],
        "body_too_large"
    );
    Ok(())
}

#[tokio::test]
async fn health_is_empty_and_assessment_rejects_get() -> TestResult {
    let health = Request::get("/healthz").body(Body::empty())?;
    let response = router().oneshot(health).await?;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(to_bytes(response.into_body(), 100).await?.is_empty());
    let wrong = Request::get(ENDPOINT).body(Body::empty())?;
    let response = router().oneshot(wrong).await?;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(response.headers()[header::ALLOW], "POST");
    Ok(())
}

#[tokio::test]
async fn repeated_json_keys_never_replace_the_first_read() -> TestResult {
    for input in [
        CORRECTED.replacen(r#""recipe":"#, r#""recipe":[], "recipe":"#, 1),
        CORRECTED.replacen(r#""sku":"#, r#""sku":"OTHER", "sku":"#, 1),
    ] {
        let response = check(input, StatusCode::UNPROCESSABLE_ENTITY).await?;
        assert_eq!(response, json!({"code":"invalid_input"}));
    }
    Ok(())
}

fn visit_orders(order: &mut [usize; 6], start: usize, orders: &mut Vec<[usize; 6]>) {
    if start == order.len() {
        orders.push(*order);
        return;
    }
    for i in start..order.len() {
        order.swap(start, i);
        visit_orders(order, start + 1, orders);
        order.swap(start, i);
    }
}

#[tokio::test]
async fn all_720_placements_have_the_same_sku_counts_and_only_one_matches() -> TestResult {
    let source: Value = serde_json::from_str(CORRECTED)?;
    let mut orders = Vec::new();
    visit_orders(&mut [0, 1, 2, 3, 4, 5], 0, &mut orders);
    orders.sort_unstable();
    orders.dedup();
    assert_eq!(orders.len(), 720);

    let (mut matched, mut hints) = (0, 0);
    for order in orders {
        let mut input = source.clone();
        let mut moved = Vec::new();
        for (destination, origin) in order.into_iter().enumerate() {
            if destination != origin {
                moved.push(&source["recipe"][destination]["slot"]);
            }
            for frame in input["frames"].as_array_mut().ok_or("missing frames")? {
                frame[destination]["sku"] = source["recipe"][origin]["sku"].clone();
            }
        }
        let body = check(input.to_string(), StatusCode::OK).await?;
        assert_eq!(body["counts"]["mismatched"], moved.len());
        assert_eq!(body["counts"]["uncertain"], 0);
        if moved.is_empty() {
            assert_eq!(body["outcome"], "matched");
            matched += 1;
        } else {
            assert_eq!(body["outcome"], "hold");
        }
        if moved.len() == 2 {
            assert_eq!(body["possible_swap"], json!(moved));
            hints += 1;
        } else {
            assert!(body["possible_swap"].is_null());
        }
    }
    assert_eq!((matched, hints), (1, 15));
    Ok(())
}
