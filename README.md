![GitHub Repo stars](https://img.shields.io/github/stars/skanehira/law-mcp?style=social)
![GitHub](https://img.shields.io/github/license/skanehira/law-mcp)
![GitHub all releases](https://img.shields.io/github/downloads/skanehira/law-mcp/total)
![GitHub CI Status](https://img.shields.io/github/actions/workflow/status/skanehira/law-mcp/ci.yaml?branch=main)
![GitHub Release Status](https://img.shields.io/github/v/release/skanehira/law-mcp)

# law-mcp
[法令API Version 2](https://laws.e-gov.go.jp/api/2/swagger-ui)のMCPサーバーです。

## Installation

e.g: Claude Code

```sh
$ claude mcp add law-mcp -s user -- law-mcp
```

## Usage

法令の概要を知りたい場合は、プロンプトにlaw_mcpを使うように指示してください。

```sh
> 電子船荷証券の法制度についてlaw_mcpを使って法令の要約を一般人向けにしてほしい

⏺ 電子船荷証券の法制度について調べて、一般人向けに要約いたします。まず関連する法令を検索します。

⏺ law-mcp - keyword_search (MCP)(keyword: "電子船荷証券", limit: 10)
  ⎿  Error: API error: http error: HTTP status client error (404 ) for url (https://laws.e-gov.go.jp/api/2/keyword?keyword=%E9%9B%B
     B%E5%AD%90%E8%88%B9%E8%8D%B7%E8%A8%BC%E5%88%B8&response_format=json&limit=10)

⏺ 直接的な「電子船荷証券」での検索では見つからなかったので、関連する用語で検索してみます。

⏺ law-mcp - keyword_search (MCP)(keyword: "船荷証券", limit: 10)
  ⎿  {                                                                                                                       
       "total_count": 77,
       "sentence_count": 10,
     … +58 lines (ctrl+o to expand)

⏺ 商法に船荷証券の規定があることがわかりました。電子化についても検索してみます。

⏺ law-mcp - keyword_search (MCP)(keyword: "電子 船荷証券", limit: 5)
  ⎿  {                                                                                                                       
       "total_count": 1,
       "sentence_count": 1,
     … +22 lines (ctrl+o to expand)

⏺ 商法の船荷証券に関する詳細な条文を確認してみます。

⏺ law-mcp - get_law_text (MCP)(id: "明治三十二年法律第四十八号")
  ⎿  Error: MCP tool "get_law_text" response (39799 tokens) exceeds maximum allowed tokens (25000). Please use pagination, 
     filtering, or limit parameters to reduce the response size.

⏺ 商法の全文は長すぎるので、電子記録債権法など電子化に関連する法律も検索してみます。

⏺ law-mcp - keyword_search (MCP)(keyword: "電子記録 債権", limit: 5)
  ⎿  {                                                                                                                       
       "total_count": 295,
       "sentence_count": 5,
     … +80 lines (ctrl+o to expand)

⏺ 電子記録債権法について詳しく調べてみます。

⏺ law-mcp - keyword_search (MCP)(keyword: "電子記録債権法", limit: 5)
  ⎿  {                                                                                                                       
       "total_count": 91,
       "sentence_count": 5,
     … +94 lines (ctrl+o to expand)

⏺ 電子記録債権法の詳細を確認します。

⏺ law-mcp - get_law_text (MCP)(id: "平成十九年法律第百二号")
  ⎿      第一章　総則                                                                                                        
           （趣旨）
           第一条
     … +612 lines (ctrl+o to expand)

⏺ 法務省や金融庁のWebサイトから電子船荷証券関連の最新情報も調べてみます。

⏺ law-mcp - keyword_search (MCP)(keyword: "運送契約 電子", limit: 3)
  ⎿  {                                                                                                                       
       "total_count": 3,
       "sentence_count": 3,
     … +58 lines (ctrl+o to expand)

⏺ 検索結果を基に、電子船荷証券の法制度について一般人向けに要約いたします。

  電子船荷証券の法制度について（一般人向け要約）

  現在の状況

  現在の日本法では、電子船荷証券に関する直接的な法整備はまだ完了していません。船荷証券については商法（明治32年法律第48号）で規
  定されていますが、これは紙の証券を前提とした従来の制度です。

  関連する法制度

  1. 商法による船荷証券の規定

  - 船荷証券とは: 海上運送で荷物を預かった証明書で、荷物の所有権を表す重要な書類
  - 記載事項: 運送品の詳細、運送人の署名、荷受人の情報など必須事項を規定
  - 機能: 荷物の引き渡し請求権、担保権設定、譲渡が可能

  2. 電子記録債権法の参考制度

  - 2007年制定: 金銭債権の電子化を実現
  - 仕組み: 紙の手形・小切手に代わる電子的な債権記録システム
  - 管理機関: 指定を受けた電子債権記録機関が電子記録を管理
  - 法的保護: 善意取得、抗弁の切断など手形と同様の効力

  電子船荷証券実現への課題

  法的課題

  1. 物権的効力: 船荷証券は荷物の所有権を表すため、電子化には特別な法整備が必要
  2. 国際統一: 海上運送は国際的なため、各国との法制度調和が重要
  3. セキュリティ: 偽造防止と真正性確保の技術的・法的担保

  実務上の課題

  1. 業界標準: 運送業界全体での統一システム構築
  2. 銀行決済: 貿易金融との連携システム整備
  3. 保険制度: 電子証券に対応した海上保険制度

  今後の展望

  - 段階的導入: まずは業界内での自主的な電子化から開始
  - 法改正: 商法の船荷証券関連条項の電子対応改正が必要
  - 国際協調: 国際海事機関(IMO)等での国際基準策定への参加

  結論: 電子船荷証券は貿易効率化に重要ですが、法制度整備にはまだ時間がかかる見込みです。電子記録債権法のような先行事例を参考に
  、段階的な制度設計が進められることが予想されます。
```
