use async_trait::async_trait;
use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::mcp_server::{ServerHandler, server_runtime};
use rust_mcp_sdk::schema::CallToolResult;
use rust_mcp_sdk::schema::TextContent;
use rust_mcp_sdk::schema::schema_utils::CallToolError;
use rust_mcp_sdk::schema::{
    Implementation, InitializeResult, LATEST_PROTOCOL_VERSION, ListToolsRequest, ListToolsResult,
    ServerCapabilities, ServerCapabilitiesTools,
};
use rust_mcp_sdk::tool_box;
use rust_mcp_sdk::{McpServer, StdioTransport, TransportOptions};
use serde::{Deserialize, Serialize};

use crate::lawapi::LawApiClient;

#[mcp_tool(
    name = "keyword_search",
    description = "法令本文の全文検索。キーワードにマッチした条文と法令メタデータを返す。検索式: AND検索（スペース区切り）、OR検索（|区切り）、NOT検索（!接頭辞）が使用可能。例: '情報 公開'（AND）, '情報公開|個人情報'（OR）, '情報 !個人情報'（NOT）"
)]
#[derive(Debug, Deserialize, Serialize, JsonSchema, Clone)]
pub struct KeywordSearchTool {
    /// 検索キーワード。検索式: スペース区切り（AND）、|区切り（OR）、!接頭辞（NOT）。例: "情報 公開", "情報公開|個人情報", "情報 !個人情報"
    pub keyword: String,
    /// 取得件数の上限（1-100、デフォルト: API既定値）
    pub limit: Option<u32>,
    /// 取得開始位置（0から開始、ページング用）
    pub offset: Option<u32>,
    /// 時点検索。特定日時点での法令を検索（YYYY-MM-DD形式）
    pub asof: Option<String>,
}

#[mcp_tool(
    name = "get_law_text",
    description = "指定した法令の本文をプレーンテキストで取得。法令番号（例: '平成十五年法律第五十七号'）、法令ID、法令改正IDで指定可能。附則や別表は除外し、本則のみを返す"
)]
#[derive(Debug, Deserialize, Serialize, JsonSchema, Clone)]
pub struct GetLawTextTool {
    /// 法令番号（"平成十五年法律第五十七号"）、法令ID、法令改正IDのいずれか
    pub id: String,
}

tool_box!(LawTools, [KeywordSearchTool, GetLawTextTool]);

pub struct LawServerHandler {
    client: LawApiClient,
}

impl LawServerHandler {
    pub fn new() -> Self {
        Self {
            client: LawApiClient::default(),
        }
    }
}

#[async_trait]
impl ServerHandler for LawServerHandler {
    async fn handle_list_tools_request(
        &self,
        _request: ListToolsRequest,
        _runtime: &dyn McpServer,
    ) -> Result<ListToolsResult, rust_mcp_sdk::schema::RpcError> {
        Ok(ListToolsResult {
            tools: LawTools::tools(),
            meta: None,
            next_cursor: None,
        })
    }

    async fn handle_call_tool_request(
        &self,
        request: rust_mcp_sdk::schema::CallToolRequest,
        _runtime: &dyn McpServer,
    ) -> Result<CallToolResult, CallToolError> {
        let params = request.params.clone();
        let tool = LawTools::try_from(params)?;
        match tool {
            LawTools::KeywordSearchTool(t) => {
                // キーワード検索APIを使用
                let response = self
                    .client
                    .keyword_search(&t.keyword, t.limit, t.offset, t.asof.as_deref())
                    .await
                    .map_err(|e| CallToolError::from_message(format!("API error: {}", e)))?;
                let result = serde_json::to_string_pretty(&response).map_err(|e| {
                    CallToolError::from_message(format!("JSON serialization error: {}", e))
                })?;
                Ok(CallToolResult::text_content(vec![TextContent::new(
                    result, None, None,
                )]))
            }
            LawTools::GetLawTextTool(t) => {
                // 法令本文取得APIを使用
                let response = self
                    .client
                    .law_text(&t.id)
                    .await
                    .map_err(|e| CallToolError::from_message(format!("API error: {}", e)))?;
                let text = response
                    .law_full_text
                    .as_ref()
                    .map(|full_text| full_text.to_text())
                    .unwrap_or_else(|| "法令本文が存在しません".to_string());
                Ok(CallToolResult::text_content(vec![TextContent::new(
                    text, None, None,
                )]))
            }
        }
    }
}

pub async fn run_stdio_server() -> Result<(), Box<dyn std::error::Error>> {
    // サーバ詳細
    let server_details = InitializeResult {
        server_info: Implementation {
            name: "law-mcp".into(),
            title: Some("law-mcp".into()),
            version: env!("CARGO_PKG_VERSION").into(),
        },
        capabilities: ServerCapabilities {
            tools: Some(ServerCapabilitiesTools { list_changed: None }),
            ..Default::default()
        },
        meta: None,
        instructions: Some("日本のe-Gov法令API v2 を検索/取得するMCPツールです".into()),
        protocol_version: LATEST_PROTOCOL_VERSION.into(),
    };

    let transport = StdioTransport::new(TransportOptions::default())?;
    let handler = LawServerHandler::new();
    let server = server_runtime::create_server(server_details, transport, handler);
    server.start().await?;
    Ok(())
}
