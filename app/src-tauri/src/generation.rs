use agent_wrapper_core::{
    build_system_prompt, build_user_prompt, extract_chat_content, parse_candidates, Candidate,
    ChatMessage, ChatOptions, ChatRequest, Config, EnhanceMode, ModelClient,
};
use tokio::sync::oneshot;

#[derive(Debug)]
pub enum EnhanceError {
    Cancelled,
    Failed(String),
}

/// Enhance through an async HTTP request so the Tauri command can be
/// interrupted. Dropping the request future closes the connection, which also
/// stops the provider from doing more work.
pub async fn enhance(
    config: &Config,
    mode: EnhanceMode,
    draft: &str,
    context: Option<&str>,
    mut cancel: oneshot::Receiver<()>,
) -> Result<Vec<Candidate>, EnhanceError> {
    let language = config.general.language;
    if draft.trim().is_empty() {
        return Err(EnhanceError::Failed(
            language
                .pick("草稿不能为空", "Draft cannot be empty")
                .into(),
        ));
    }
    if cancel.try_recv().is_ok() {
        return Err(EnhanceError::Cancelled);
    }

    let count = config.general.candidate_count.clamp(1, 9);
    let system = build_system_prompt(mode, count);
    let user = build_user_prompt(draft, context);
    let client = ModelClient::from_config(config);
    let max_tokens = (600 + count as u32 * 1200).min(8000);
    let ChatRequest {
        url,
        api_key,
        payload,
    } = client.build_chat_request(
        &[
            ChatMessage::new("system", system),
            ChatMessage::new("user", user),
        ],
        ChatOptions {
            model: Some(config.model.model.clone()),
            temperature: config.model.temperature,
            max_tokens: Some(max_tokens),
        },
    );

    let http = reqwest::Client::builder()
        .timeout(client.timeout())
        .build()
        .map_err(|error| {
            EnhanceError::Failed(format!(
                "{}: {error}",
                language.pick("无法创建模型请求", "Could not create the model request")
            ))
        })?;
    let mut request = http.post(&url).json(&payload);
    if let Some(key) = api_key {
        request = request.bearer_auth(key);
    }
    let request_url = url.clone();
    let future = async move {
        let response = request.send().await.map_err(|error| {
            EnhanceError::Failed(format!(
                "{}: {error}",
                language.pick("模型请求失败", "Model request failed")
            ))
        })?;
        let status = response.status();
        let body = response.text().await.map_err(|error| {
            EnhanceError::Failed(format!(
                "{}: {error}",
                language.pick("读取模型响应失败", "Could not read the model response")
            ))
        })?;
        if !status.is_success() {
            let body = agent_wrapper_core::truncate_chars(body.trim(), 400);
            return Err(EnhanceError::Failed(format!(
                "{request_url} {} HTTP {status}: {body}",
                language.pick("返回", "returned")
            )));
        }
        let value: serde_json::Value = serde_json::from_str(&body).map_err(|error| {
            EnhanceError::Failed(format!(
                "{}: {error}",
                language.pick("模型响应不是有效 JSON", "Model response is not valid JSON")
            ))
        })?;
        let content = extract_chat_content(&value).ok_or_else(|| {
            EnhanceError::Failed(format!(
                "{}: {}",
                language.pick(
                    "模型响应中没有候选内容",
                    "No candidate content in the model response"
                ),
                agent_wrapper_core::truncate_chars(&value.to_string(), 400)
            ))
        })?;
        parse_candidates(&content, count).map_err(|error| EnhanceError::Failed(error.to_string()))
    };

    tokio::select! {
        biased;
        _ = &mut cancel => Err(EnhanceError::Cancelled),
        result = future => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_wrapper_core::ModelProvider;
    use std::io::Read;
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    #[test]
    fn cancellation_returns_without_waiting_for_the_model() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buffer = [0u8; 4096];
                let _ = stream.read(&mut buffer);
                // A real provider would keep generating here; the test only
                // needs the request to be in flight and unanswered.
                std::thread::sleep(Duration::from_secs(3));
            }
        });

        let mut config = Config::default();
        config.model.provider = ModelProvider::OpenAi;
        config.model.endpoint = format!("http://127.0.0.1:{port}");
        config.model.model = "mock".to_string();
        config.model.api_key.clear();

        let (cancel_tx, cancel_rx) = oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            let _ = cancel_tx.send(());
        });

        let started = Instant::now();
        let outcome = tauri::async_runtime::block_on(enhance(
            &config,
            EnhanceMode::Dev,
            "please add a login endpoint",
            None,
            cancel_rx,
        ));
        assert!(matches!(outcome, Err(EnhanceError::Cancelled)));
        assert!(started.elapsed() < Duration::from_secs(2));
    }
}
