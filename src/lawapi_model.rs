use serde::{Deserialize, Serialize};

// 最小限のスキーマ。必要な項目のみ定義。
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct KeywordResponse {
    pub total_count: Option<u64>,
    pub sentence_count: Option<u64>,
    pub next_offset: Option<u64>,
    pub items: Option<Vec<KeywordItem>>, // API上は `items`
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct KeywordItem {
    pub law_info: Option<LawInfo>,
    pub revision_info: Option<RevisionInfo>,
    pub sentences: Option<Vec<Sentence>>, // ヒット箇所
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LawInfo {
    pub law_id: Option<String>,
    pub law_num: Option<String>,
    pub promulgation_date: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct RevisionInfo {
    pub law_revision_id: Option<String>,
    pub law_title: Option<String>,
    pub amendment_promulgate_date: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Sentence {
    pub position: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LawDataResponse {
    pub law_info: Option<LawInfo>,
    pub revision_info: Option<RevisionInfo>,
    pub law_full_text: Option<LawFullText>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LawFullText {
    pub tag: String,
    #[serde(default)]
    pub attr: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub children: Vec<LawElement>,
}

impl LawFullText {
    /// 構造化された法令データをプレーンテキストに変換
    pub fn to_text(&self) -> String {
        let mut result = String::new();
        self.append_text(&mut result, 0);
        result
    }

    fn append_text(&self, result: &mut String, depth: usize) {
        // インデント
        let indent = "  ".repeat(depth);

        // タグに応じて特別な処理
        match self.tag.as_str() {
            "LawTitle" => {
                result.push_str(&format!("{}【{}】\n", indent, self.get_text_content()));
            }
            "ArticleTitle" => {
                result.push_str(&format!("{}{}\n", indent, self.get_text_content()));
            }
            "ArticleCaption" => {
                result.push_str(&format!("{}{}\n", indent, self.get_text_content()));
            }
            "Paragraph" => {
                let text = self.get_text_content();
                if !text.trim().is_empty() {
                    result.push_str(&format!("{}{}\n", indent, text));
                }
            }
            "Item" => {
                let text = self.get_text_content();
                if !text.trim().is_empty() {
                    result.push_str(&format!("{}・{}\n", indent, text));
                }
            }
            _ => {
                // その他のタグは再帰的に処理
                for child in &self.children {
                    match child {
                        LawElement::Text(text) => {
                            let trimmed = text.trim();
                            if !trimmed.is_empty() {
                                result.push_str(&format!("{}{}\n", indent, trimmed));
                            }
                        }
                        LawElement::Node(node) => {
                            node.append_text(result, depth + 1);
                        }
                    }
                }
            }
        }
    }

    fn get_text_content(&self) -> String {
        let mut text = String::new();
        for child in &self.children {
            match child {
                LawElement::Text(t) => text.push_str(t),
                LawElement::Node(node) => text.push_str(&node.get_text_content()),
            }
        }
        text
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(untagged)]
pub enum LawElement {
    Text(String),
    Node(LawFullText),
}
