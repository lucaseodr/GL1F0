//! The model returns bounded data only. Never evaluate code or follow paths from its response.
use super::{Result, Source, Style};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{env, io::Cursor, time::Duration};

const STYLE: &str = include_str!("../prompt.txt");

pub fn parse(text: &str) -> Result<Style> {
    let t = text.trim();
    let t = t
        .strip_prefix("```json")
        .or_else(|| t.strip_prefix("```"))
        .unwrap_or(t);
    let t = t.trim().strip_suffix("```").unwrap_or(t);
    Ok(serde_json::from_str(t.trim())?)
}

fn sheet(source: &Source) -> Result<String> {
    if source.frames.is_empty() {
        return Err("Mídia vazia".into());
    }
    let n = source.frames.len().min(3);
    let mut sheet = image::RgbaImage::new(320 * n as u32, 180);
    for i in 0..n {
        let f = &source.frames[i * (source.frames.len() - 1) / (n - 1).max(1)].0;
        let img = image::imageops::resize(
            f,
            f.width(),
            (f.height() * 3) / 2,
            image::imageops::FilterType::Triangle,
        );
        image::imageops::replace(
            &mut sheet,
            &img,
            320 * i as i64 + (320 - img.width() as i64) / 2,
            (180 - img.height() as i64) / 2,
        );
    }
    let mut png = Cursor::new(Vec::new());
    sheet.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(png.into_inner())
    ))
}

fn endpoint(url: &str) -> Result<()> {
    let uri: ureq::http::Uri = url.parse()?;
    let host = uri.host().ok_or("Endpoint sem host")?;
    let local = matches!(host, "localhost" | "127.0.0.1" | "[::1]");
    if uri.authority().is_some_and(|a| a.as_str().contains('@'))
        || uri.query().is_some()
        || !(uri.scheme_str() == Some("https") || (local && uri.scheme_str() == Some("http")))
    {
        return Err("Use HTTPS ou HTTP local, sem credenciais na URL".into());
    }
    Ok(())
}

pub fn request(source: &Source, prompt: &str, vision: bool) -> Result<Style> {
    let url = env::var("GLIFO_AI_URL")
        .map_err(|_| "Defina GLIFO_AI_URL com o endpoint completo de chat/completions")?;
    endpoint(&url)?;
    let model = env::var("GLIFO_AI_MODEL").map_err(|_| "Defina GLIFO_AI_MODEL")?;
    let content = if vision {
        json!([{"type":"text","text":prompt},{"type":"image_url","image_url":{"url":sheet(source)?}}])
    } else {
        json!(prompt)
    };
    let body = json!({"model":model,"messages":[{"role":"system","content":STYLE},{"role":"user","content":content}],"stream":false});
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(90)))
        .build()
        .into();
    let mut req = agent.post(&url).header("Content-Type", "application/json");
    if let Ok(key) = env::var("GLIFO_AI_KEY")
        && !key.is_empty()
    {
        req = req.header("Authorization", format!("Bearer {key}"));
    }
    let mut response = req.send(body.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()).into());
    }
    let raw = response
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_to_string()?;
    let value: Value = serde_json::from_str(&raw)?;
    let text = value["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("Resposta sem choices[0].message.content")?;
    parse(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_data_only() {
        assert!(parse("{\"command\":\"anything\"}").is_err());
        assert!(parse("```json\n{\"gamma\":0.5}\n```").is_ok());
        assert!(endpoint("http://127.0.0.1:8000/chat").is_ok());
        assert!(endpoint("https://example.org/v1/chat/completions").is_ok());
        assert!(endpoint("http://127.0.0.1.example.org/").is_err());
        assert!(endpoint("https://secret@example.org/").is_err());
    }
}
