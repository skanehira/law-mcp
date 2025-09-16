use reqwest::Url;
use reqwest::header::{ACCEPT, HeaderMap, HeaderValue};
use thiserror::Error;

use crate::lawapi_model::{KeywordResponse, LawDataResponse};

const DEFAULT_BASE: &str = "https://laws.e-gov.go.jp/api/2/";

#[derive(Debug, Error)]
pub enum LawApiError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("url error: {0}")]
    Url(#[from] url::ParseError),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Clone, Debug)]
pub struct LawApiClient {
    base: Url,
    http: reqwest::Client,
}

impl Default for LawApiClient {
    fn default() -> Self {
        let base = Url::parse(DEFAULT_BASE).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        let http = reqwest::Client::builder()
            .user_agent(format!("law-mcp/{}", env!("CARGO_PKG_VERSION")))
            .default_headers(headers)
            .build()
            .expect("build client");
        Self { base, http }
    }
}

impl LawApiClient {
    pub async fn keyword_search(
        &self,
        keyword: &str,
        limit: Option<u32>,
        offset: Option<u32>,
        asof: Option<&str>,
    ) -> Result<KeywordResponse, LawApiError> {
        let mut url = self.base.join("keyword")?;
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("keyword", keyword);
            qp.append_pair("response_format", "json");
            if let Some(l) = limit {
                qp.append_pair("limit", &l.to_string());
            }
            if let Some(o) = offset {
                qp.append_pair("offset", &o.to_string());
            }
            if let Some(a) = asof {
                qp.append_pair("asof", a);
            }
        }
        let res = self.http.get(url).send().await?.error_for_status()?;
        let body: KeywordResponse = res.json().await?;
        Ok(body)
    }

    pub async fn law_text(&self, id_or_num: &str) -> Result<LawDataResponse, LawApiError> {
        let mut url = self
            .base
            .join(&format!("law_data/{}", urlencoding::encode(id_or_num)))?;
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("response_format", "json");
            qp.append_pair("omit_amendment_suppl_provision", "true");
            qp.append_pair("elm", "MainProvision");
        }
        let res = self.http.get(url).send().await?.error_for_status()?;
        let body: LawDataResponse = res.json().await?;
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_keyword_search() {
        let client = LawApiClient::default();

        // 個人情報に関する検索
        let response = client
            .keyword_search("個人情報", Some(1), None, None)
            .await
            .unwrap();

        if response.total_count.is_some() {
            assert!(response.total_count.unwrap() > 0);
        }

        let items = response.items.unwrap();
        assert!(!items.is_empty());
        let item = &items[0];
        assert!(item.law_info.is_some() || item.revision_info.is_some());
    }

    #[tokio::test]
    async fn test_law_text() {
        let client = LawApiClient::default();

        // 個人情報保護法のテスト (法令番号)
        let response = client.law_text("平成十五年法律第五十七号").await.unwrap();
        assert!(response.law_info.is_some());
        assert!(response.revision_info.is_some());
        assert!(response.law_full_text.is_some());

        if let Some(law_info) = &response.law_info {
            assert!(law_info.law_num.is_some());
        }
    }
}
