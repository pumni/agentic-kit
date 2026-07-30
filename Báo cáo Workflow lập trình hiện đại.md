# Báo cáo: Workflow lập trình hiện đại với Claude Code, Codex CLI, OpenCode và các coding agent

**Phiên bản:** 1.0
**Ngày cập nhật:** 30 tháng 7 năm 2026
**Phạm vi:** Phát triển phần mềm, xây dựng sản phẩm, bảo trì hệ thống, tự động hóa kỹ thuật và vận hành repository bằng coding agent.

---

## Mục lục

1. Tóm tắt điều hành
2. Sự chuyển dịch từ AI hỗ trợ sang agentic software engineering
3. Mô hình tư duy thống nhất cho coding agent
4. So sánh Claude Code, Codex CLI và OpenCode
5. Kiến trúc repository dành cho agent
6. Thiết kế instruction và context
7. Phân loại nhiệm vụ và mức độ tự chủ
8. Workflow chuẩn từ yêu cầu đến merge
9. Prompting và task specification
10. Context engineering và quản lý session
11. Skills, commands, hooks, plugins và MCP
12. Subagent, multi-agent và chạy song song
13. Kiểm thử, verification và evidence
14. Review code bằng agent
15. Bảo mật, sandbox và permission
16. Tích hợp GitHub, CI/CD và automation
17. Workflow cho từng loại công việc
18. Đo lường hiệu quả và xây dựng eval
19. Quản trị coding agent trong đội nhóm
20. Lộ trình triển khai thực tế
21. Mẫu cấu trúc và cấu hình tham khảo
22. Các anti-pattern cần tránh
23. Kết luận

---

# 1. Tóm tắt điều hành

Coding agent hiện đại không còn chỉ là công cụ hoàn thành code hoặc sinh một vài hàm từ mô tả tự nhiên. Claude Code, Codex CLI và OpenCode đều có khả năng đọc repository, chỉnh sửa nhiều file, chạy command, sử dụng công cụ ngoài, gọi subagent, duy trì instruction của dự án và tham gia vào những workflow kéo dài từ điều tra lỗi đến mở pull request. Claude Code hoạt động trên terminal, IDE, desktop và web; Codex có CLI, IDE, desktop, cloud và các giao diện automation; OpenCode cung cấp terminal interface, desktop app, IDE extension và khả năng lựa chọn nhiều nhà cung cấp model.

Tuy nhiên, model hoặc coding agent mạnh không tự động tạo ra quy trình phát triển phần mềm tốt. Kết quả phụ thuộc rất lớn vào hệ thống bao quanh agent:

```text
Intent
+ Repository context
+ Tooling
+ Permission boundaries
+ Verification
+ Isolation
+ Observability
+ Recovery
= Reliable agentic development
```

Xu hướng tiên tiến nhất hiện nay có thể được tóm tắt bằng sự chuyển đổi:

```text
Prompt engineering
→ Context engineering
→ Harness engineering
→ Agent operations
```

Trong đó:

* **Prompt engineering** tối ưu yêu cầu trong từng cuộc hội thoại.
* **Context engineering** quyết định thông tin nào được cung cấp, khi nào và ở dạng nào.
* **Harness engineering** xây dựng repository, công cụ, sandbox, linter, test và feedback loop để agent hoạt động đáng tin cậy.
* **Agent operations** quản lý nhiều task run, chi phí, quyền hạn, trạng thái, audit log và tự động hóa lâu dài.

OpenAI mô tả một repository agent-first mà nhiệm vụ chính của kỹ sư chuyển từ trực tiếp viết code sang thiết kế môi trường, đặc tả ý định và xây dựng feedback loop cho agent. Trong thử nghiệm nội bộ được công bố, repository sử dụng documentation có cấu trúc, execution plan, custom linter, structural test và các quy trình “garbage collection” định kỳ để hạn chế architectural drift. Đây là một thử nghiệm cụ thể, không phải bằng chứng rằng mọi dự án có thể đạt cùng kết quả, nhưng nó cho thấy hướng phát triển quan trọng của agentic engineering.

Luận điểm trung tâm của báo cáo này là:

> Đơn vị cơ bản của phát triển phần mềm bằng agent không phải prompt, commit hay pull request. Đó là một **task run được cô lập, có mục tiêu rõ ràng, quyền hạn giới hạn, bằng chứng kiểm chứng, lịch sử thực thi và đường phục hồi**.

---

# 2. Sự chuyển dịch từ AI hỗ trợ sang agentic software engineering

## 2.1 Ba thế hệ công cụ lập trình AI

### Thế hệ 1: Autocomplete

AI dự đoán đoạn code tiếp theo trong editor.

```text
Input: code hiện tại
Output: vài token hoặc một block code
```

Con người vẫn chủ động hoàn toàn trong việc:

* tìm file;
* hiểu hệ thống;
* quyết định kiến trúc;
* chạy test;
* sửa lỗi;
* tạo commit.

### Thế hệ 2: Conversational coding assistant

AI nhận câu hỏi, giải thích code, sinh hàm hoặc đề xuất patch.

```text
Input: câu hỏi + đoạn code được cung cấp
Output: giải thích, snippet hoặc diff đề xuất
```

Điểm yếu chính là AI chỉ nhìn thấy phần context mà người dùng đưa vào.

### Thế hệ 3: Coding agent

Agent trực tiếp:

* duyệt repository;
* tìm kiếm symbol và pattern;
* đọc Git history;
* sửa nhiều file;
* chạy shell command;
* chạy test;
* gọi browser, MCP hoặc custom tool;
* tự sửa sau khi validation thất bại;
* tạo branch, commit hoặc pull request;
* phân công việc cho subagent.

Codex CLI được thiết kế như một local software agent có khả năng thao tác trong repository và có thể được gọi bằng `codex exec` trong script hoặc pipeline. Claude Code tự mô tả là agentic coding environment có khả năng đọc codebase, chỉnh sửa file, chạy command và tích hợp với các công cụ phát triển. OpenCode là coding agent mã nguồn mở, hỗ trợ terminal, desktop và IDE, đồng thời cho phép kết nối nhiều model provider.

## 2.2 Vai trò mới của kỹ sư phần mềm

Trong workflow truyền thống:

```text
Kỹ sư
→ đọc yêu cầu
→ thiết kế
→ viết code
→ test
→ review
→ triển khai
```

Trong workflow agent-first:

```text
Kỹ sư
→ định nghĩa outcome
→ thiết kế constraints
→ chuẩn bị harness
→ giao task
→ đánh giá evidence
→ xử lý exception
```

Agent đảm nhiệm phần lớn hoạt động thực thi:

```text
Agent
→ điều tra
→ lập hypothesis
→ sửa code
→ chạy validation
→ tự hiệu chỉnh
→ chuẩn bị diff và evidence
```

Con người không mất vai trò. Vai trò được chuyển lên tầng trừu tượng cao hơn:

* chủ sở hữu mục tiêu;
* người quản trị kiến trúc;
* người thiết kế constraint;
* người đánh giá trade-off;
* người kiểm soát rủi ro;
* người quyết định khi evidence chưa đủ.

---

# 3. Mô hình tư duy thống nhất cho coding agent

Một coding agent có thể được mô hình hóa qua sáu thành phần.

## 3.1 Model

Model thực hiện reasoning, lựa chọn tool và sinh nội dung.

Model ảnh hưởng đến:

* khả năng hiểu code;
* khả năng lập kế hoạch;
* độ chính xác khi chỉnh sửa;
* khả năng xử lý context dài;
* tốc độ;
* chi phí;
* mức độ chủ động.

Tuy nhiên, model chỉ là một phần của hệ thống.

## 3.2 Harness

Harness là lớp phần mềm kết nối model với:

* filesystem;
* shell;
* Git;
* tool;
* sandbox;
* session;
* permission;
* compaction;
* MCP;
* subagent;
* UI.

OpenAI mô tả Codex harness như lớp quản lý agent loop, thread lifecycle, config, authentication, tool execution, sandbox, MCP và skills.

Hai công cụ sử dụng cùng một model nhưng harness khác nhau có thể tạo ra kết quả rất khác.

## 3.3 Environment

Environment bao gồm:

* checkout hoặc worktree;
* dependency đã cài;
* SDK;
* compiler;
* database;
* container;
* credential;
* network;
* các service phụ trợ.

Một task thất bại vì môi trường thiếu dependency không đồng nghĩa model không đủ khả năng.

## 3.4 Context

Context bao gồm:

* task prompt;
* instruction file;
* source code đã đọc;
* command output;
* tài liệu;
* Git diff;
* lịch sử session;
* kết quả từ tool;
* ghi nhớ trước đó.

Context quá ít khiến agent đoán. Context quá nhiều làm loãng các constraint quan trọng.

## 3.5 Feedback loop

Agent cần tín hiệu về việc thay đổi đúng hay sai:

```text
Edit
→ compile
→ test
→ inspect output
→ revise
```

Không có feedback loop, agent chỉ có thể đánh giá code dựa trên hình thức.

## 3.6 Control system

Control system xác định:

* agent được đọc gì;
* được sửa gì;
* được chạy command nào;
* được truy cập network hay không;
* được dùng credential nào;
* khi nào phải xin phép;
* khi nào phải dừng;
* output nào có thể block merge.

---

# 4. So sánh Claude Code, Codex CLI và OpenCode

## 4.1 Bảng so sánh định hướng

| Tiêu chí              | Claude Code                                        | Codex CLI                                                              | OpenCode                                                   |
| --------------------- | -------------------------------------------------- | ---------------------------------------------------------------------- | ---------------------------------------------------------- |
| Định hướng chính      | Agentic coding environment của Anthropic           | Local agent và hệ sinh thái Codex của OpenAI                           | Coding agent mã nguồn mở, đa provider                      |
| Giao diện             | Terminal, IDE, desktop, web                        | CLI, IDE, desktop, cloud                                               | Terminal, desktop, IDE                                     |
| Instruction chính     | `CLAUDE.md`, rules, settings                       | `AGENTS.md`, `.codex/` config                                          | `AGENTS.md`, `opencode.json`, hỗ trợ fallback `CLAUDE.md`  |
| Workflow tái sử dụng  | Skills, commands, plugins                          | Skills, plugins                                                        | Skills, commands, plugins                                  |
| Lifecycle enforcement | Hooks                                              | Hooks                                                                  | Plugin hooks và permission                                 |
| External integration  | MCP, plugins, Agent SDK                            | MCP, plugins, SDK, App Server                                          | MCP, plugins, SDK, custom tools                            |
| Subagent              | Custom subagents                                   | Configurable subagents                                                 | Primary agents và subagents                                |
| Parallel isolation    | Worktree trực tiếp trong CLI                       | Worktree thủ công trong CLI; managed worktree ở một số giao diện Codex | Thường cần quản lý checkout/worktree bên ngoài             |
| Model provider        | Anthropic hoặc các nền tảng triển khai được hỗ trợ | OpenAI/Codex models                                                    | Nhiều provider                                             |
| Mã nguồn mở           | Không phải toàn bộ sản phẩm                        | Codex CLI có repository mã nguồn mở                                    | Mã nguồn mở                                                |
| Trường hợp mạnh       | Workflow sâu, hook, context và subagent            | Hệ sinh thái Codex, sandbox, automation và orchestration               | Tùy biến, đa model, kiểm soát stack và tránh khóa provider |

Các khả năng cụ thể thay đổi nhanh. Bảng trên phản ánh tài liệu chính thức tại thời điểm báo cáo. Claude Code hiện có hooks, permissions, sandbox, worktree, subagent và experimental agent teams. Codex hỗ trợ `AGENTS.md`, sandbox và approval policy, skills, hooks, MCP, subagents và non-interactive execution. OpenCode hỗ trợ custom agents, permissions, `AGENTS.md`, skills, MCP, plugins, custom tools và GitHub Actions integration.

## 4.2 Claude Code

Claude Code đặc biệt phù hợp khi cần:

* terminal workflow tương tác sâu;
* quản lý context và session;
* deterministic hooks;
* custom subagent;
* worktree isolation tích hợp;
* phân quyền theo tool và command pattern;
* chạy headless hoặc tích hợp Agent SDK;
* phối hợp nhiều Claude session.

Claude Code hỗ trợ tạo worktree trực tiếp bằng `--worktree`, cho phép cấu hình subagent với `isolation: worktree`, và có agent teams để nhiều session dùng context riêng, task list chung và messaging. Agent teams vẫn là tính năng experimental nên không nên được xem là mặc định cho production workflow.

Claude Code hooks có thể là shell command, HTTP endpoint hoặc LLM prompt được kích hoạt tại các lifecycle point. Hooks phù hợp với những điều phải luôn xảy ra, như kiểm tra command, format file, ghi audit log hoặc chạy validation khi agent chuẩn bị dừng.

## 4.3 Codex CLI

Codex CLI phù hợp khi cần:

* agent chạy trực tiếp trong repository cục bộ;
* sandbox và approval policy rõ ràng;
* instruction phân cấp bằng `AGENTS.md`;
* chạy interactive và non-interactive;
* tích hợp với script, CI, GitHub Action hoặc SDK;
* dùng Codex như MCP server;
* xây workflow thống nhất với hệ sinh thái Codex.

Codex phân biệt sandbox—khả năng kỹ thuật mà agent được phép thực hiện—với approval policy—trường hợp agent phải dừng xin phép. OpenAI khuyến nghị bắt đầu với quyền chặt, sau đó chỉ mở rộng đối với repository và workflow đã được tin cậy.

Codex đọc `AGENTS.md` theo hierarchy từ phạm vi người dùng đến project root và working directory. Các file gần working directory hơn có thể cung cấp rule chuyên biệt hơn.

Codex hiện cũng hỗ trợ skills, plugins, hooks, MCP và configurable subagents. `codex exec` cho phép đưa agent vào những workflow không tương tác hoặc pipeline có thể lặp lại.

## 4.4 OpenCode

OpenCode phù hợp khi cần:

* lựa chọn model hoặc provider linh hoạt;
* kiểm soát stack agent;
* công cụ mã nguồn mở;
* tùy biến agent, command, skill, plugin và tool;
* dùng chung một harness với nhiều model;
* tích hợp agent vào GitHub Actions;
* giảm phụ thuộc vào một vendor.

OpenCode hỗ trợ hai nhóm agent chính: primary agent và subagent. Mỗi agent có thể cấu hình model, prompt, tool và permission. Permission có thể đặt thành `allow`, `ask` hoặc `deny`, đồng thời một số tool hỗ trợ pattern để kiểm soát chi tiết hơn.

OpenCode sử dụng `AGENTS.md` cho instruction dự án, có thể fallback sang `CLAUDE.md`, và cho phép khai báo thêm các instruction file trong `opencode.json`. OpenCode cũng hỗ trợ cấu trúc skill tương thích với `.claude/skills` và `.agents/skills`, giúp tăng khả năng tái sử dụng giữa các harness.

OpenCode có LSP integration, nhưng tài liệu của chính dự án lưu ý rằng trong nhiều repository, lint và typecheck CLI có thể tạo feedback ổn định hơn LSP vì language server có thể tiêu thụ nhiều tài nguyên hoặc lệch trạng thái.

## 4.5 Không chọn công cụ chỉ bằng chất lượng model

Quyết định lựa chọn nên đánh giá đồng thời:

```text
Model capability
+ Harness capability
+ Security model
+ Extension model
+ Provider strategy
+ Team workflow
+ Cost predictability
+ Auditability
```

Một model mạnh nhưng bị đặt trong harness thiếu test, thiếu sandbox và thiếu project context có thể kém hiệu quả hơn một model vừa phải trong repository được chuẩn hóa tốt.

---

# 5. Kiến trúc repository dành cho agent

## 5.1 Repository là hệ thống record chính

Thông tin quan trọng không nên chỉ tồn tại trong:

* lịch sử chat;
* Slack;
* tài liệu cá nhân;
* trí nhớ của kỹ sư;
* cuộc họp không được ghi lại.

Từ góc nhìn agent, thông tin không thể tìm thấy trong repository hoặc tool được cấp gần như không tồn tại.

OpenAI cho biết cách dùng một `AGENTS.md` khổng lồ không hiệu quả trong repository agent-first của họ. Thay vào đó, `AGENTS.md` được dùng như mục lục ngắn, còn kiến thức chi tiết được tổ chức trong `docs/` và tải theo nhu cầu.

## 5.2 Cấu trúc đề xuất

```text
repository/
├── AGENTS.md
├── CLAUDE.md
├── README.md
├── ARCHITECTURE.md
├── CONTRIBUTING.md
│
├── docs/
│   ├── index.md
│   ├── architecture/
│   │   ├── system-context.md
│   │   ├── domain-boundaries.md
│   │   ├── dependency-rules.md
│   │   └── data-flow.md
│   ├── development/
│   │   ├── local-setup.md
│   │   ├── testing.md
│   │   ├── debugging.md
│   │   └── release.md
│   ├── decisions/
│   │   ├── ADR-0001-example.md
│   │   └── index.md
│   ├── plans/
│   │   ├── active/
│   │   ├── completed/
│   │   └── debt/
│   ├── runbooks/
│   └── quality/
│       ├── invariants.md
│       └── scorecard.md
│
├── scripts/
│   ├── bootstrap
│   ├── verify
│   ├── test-targeted
│   ├── check-architecture
│   └── agent-doctor
│
├── .claude/
│   ├── settings.json
│   ├── rules/
│   ├── agents/
│   ├── skills/
│   └── hooks/
│
├── .codex/
│   ├── config.toml
│   ├── hooks.json
│   ├── agents/
│   └── skills/
│
├── .opencode/
│   ├── agents/
│   ├── commands/
│   ├── skills/
│   ├── plugins/
│   └── tools/
│
├── opencode.json
└── .github/
    └── workflows/
```

Không nhất thiết phải tạo tất cả thư mục từ ngày đầu. Chỉ thêm artifact khi chúng giải quyết một vấn đề lặp lại.

## 5.3 Progressive disclosure

Agent không nên phải đọc toàn bộ documentation trước mọi task.

Context nên được mở dần:

```text
AGENTS.md
→ architecture index
→ domain document
→ implementation details
→ source code
```

`AGENTS.md` nên trả lời:

1. Repository này là gì?
2. Những khu vực chính nằm ở đâu?
3. Command chuẩn là gì?
4. Những constraint nào luôn phải tuân thủ?
5. Khi cần thông tin sâu hơn thì đọc file nào?
6. Definition of done là gì?

## 5.4 Documentation phải kiểm chứng được

Documentation tốt không chỉ được viết. Nó phải có cơ chế phát hiện drift:

* link checker;
* file ownership;
* freshness metadata;
* structural validation;
* executable examples;
* test đối với command trong tài liệu;
* agent định kỳ tìm tài liệu mâu thuẫn với code.

---

# 6. Thiết kế instruction và context

## 6.1 Phân biệt các loại instruction

| Loại                   | Mục đích              | Ví dụ                                     |
| ---------------------- | --------------------- | ----------------------------------------- |
| Global instruction     | Sở thích cá nhân      | Cách trình bày, mức verbosity             |
| Repository instruction | Quy tắc toàn dự án    | Command, architecture, definition of done |
| Directory instruction  | Quy tắc một domain    | Payment, frontend, infrastructure         |
| Task prompt            | Mục tiêu hiện tại     | Fix duplicate webhook                     |
| Skill                  | Quy trình tái sử dụng | Release, migration, incident triage       |
| Hook/policy            | Điều kiện bắt buộc    | Chặn secret, chạy formatter               |
| Test/linter            | Invariant máy móc     | Dependency direction, schema validation   |

## 6.2 Những gì nên đặt trong `AGENTS.md` hoặc `CLAUDE.md`

Nên đặt:

* bản đồ repository;
* command chuẩn;
* pattern kiến trúc;
* những điều cấm có giá trị lâu dài;
* definition of done;
* đường dẫn đến tài liệu chi tiết;
* quy tắc review;
* các lỗi agent thường lặp lại.

Không nên đặt:

* toàn bộ API documentation;
* hàng trăm coding style rule đã có formatter;
* kế hoạch của một task tạm thời;
* credential;
* dữ liệu production;
* hướng dẫn dài chỉ dùng cho một workflow;
* nội dung có thể được enforcement bằng linter.

Codex khuyến nghị giữ `AGENTS.md` nhỏ và dùng nó cho build/test command, review expectation, repository convention và directory-specific instruction. Claude Code cũng khuyến nghị giữ memory file có tính chọn lọc thay vì đưa mọi thông tin vào context thường trực.

## 6.3 Rule mang tính advisory và invariant bắt buộc

Instruction:

```markdown
- Không import database client trực tiếp trong service.
```

Agent có thể quên hoặc hiểu sai.

Structural linter:

```text
ARCH-102: src/services/payment.ts imports src/db/client.ts.

Services may only access persistence through repository interfaces.
Add the operation to PaymentRepository and inject the implementation.
```

Linter vừa enforce rule vừa đưa hướng sửa vào feedback loop.

Nguyên tắc:

```text
Điều nên làm
→ documentation.

Điều phải luôn làm
→ hook, test hoặc linter.

Điều tuyệt đối không được làm
→ sandbox, deny rule hoặc infrastructure boundary.
```

## 6.4 Vendor-neutral context

Đối với repository dùng nhiều agent, nên có tài liệu chung:

```text
docs/agent-guide.md
```

Sau đó:

```markdown
# AGENTS.md

Read `docs/agent-guide.md`.

Codex-specific:
- Use repository skills where applicable.
```

```markdown
# CLAUDE.md

@docs/agent-guide.md

Claude-specific:
- Use plan mode for high-risk changes.
```

OpenCode có thể khai báo instruction bổ sung:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "instructions": [
    "docs/agent-guide.md",
    "docs/development/*.md"
  ]
}
```

OpenCode chính thức hỗ trợ trường `instructions` và glob pattern để kết hợp tài liệu với `AGENTS.md`.

---

# 7. Phân loại nhiệm vụ và mức độ tự chủ

Không nên cấp cùng một mức quyền cho mọi task.

## 7.1 Ma trận rủi ro

Đánh giá task theo năm trục:

```text
Scope
Reversibility
Data sensitivity
External side effects
Verification strength
```

## 7.2 Bốn cấp nhiệm vụ

### Cấp A — Local và dễ đảo ngược

Ví dụ:

* sửa typo;
* thêm test;
* đổi tên private symbol;
* cập nhật documentation;
* sửa lint error.

Workflow:

```text
Inspect → edit → targeted check → diff review
```

Agent có thể hoạt động khá tự chủ trong workspace.

### Cấp B — Thay đổi chức năng thông thường

Ví dụ:

* thêm API endpoint;
* sửa bug nghiệp vụ;
* thêm component;
* refactor một module;
* nâng cấp dependency nhỏ.

Workflow:

```text
Explore → brief plan → implement → verify → review
```

Cần acceptance criteria rõ.

### Cấp C — Thay đổi rủi ro cao

Ví dụ:

* authentication;
* authorization;
* payment;
* migration dữ liệu;
* public API;
* concurrency;
* infrastructure;
* dependency lớn.

Workflow:

```text
Spec
→ threat/risk analysis
→ versioned execution plan
→ isolated worktree
→ checkpoints
→ independent review
→ human approval
```

### Cấp D — External hoặc irreversible

Ví dụ:

* production deployment;
* xóa dữ liệu;
* thay đổi IAM;
* gửi thông báo tới người dùng;
* publish package;
* merge vào protected branch;
* thay đổi billing.

Agent không nên có quyền thực hiện trực tiếp theo mặc định.

Workflow:

```text
Agent prepares
→ deterministic validation
→ human reviews evidence
→ separate controlled executor performs action
```

## 7.3 Adaptive autonomy

Autonomy nên được cấp theo năng lực đã chứng minh:

```text
Autonomy budget
∝ Verification strength
× Environment isolation
× Task reversibility
× Historical reliability
```

Không tăng quyền chỉ vì agent thường xuyên yêu cầu approval. Nếu approval xuất hiện quá nhiều, cần sửa permission profile hoặc environment thay vì chuyển sang full access một cách tùy tiện.

---

# 8. Workflow chuẩn từ yêu cầu đến merge

## 8.1 Giai đoạn 1: Intake

Xác định:

* outcome;
* user-visible behavior;
* scope;
* non-goals;
* constraints;
* acceptance criteria;
* risk;
* required evidence.

Đầu ra là một task đủ rõ để agent biết lúc nào nên dừng.

## 8.2 Giai đoạn 2: Environment preparation

Trước khi triển khai:

* xác nhận branch;
* tạo worktree nếu cần;
* cài dependency;
* xác nhận test baseline;
* kiểm tra service phụ trợ;
* chọn permission profile;
* cấp credential tối thiểu;
* xác nhận repository sạch.

Một script như `scripts/agent-doctor` có thể tự động kiểm tra các điều kiện này.

## 8.3 Giai đoạn 3: Reconnaissance

Agent điều tra:

* entry point;
* data flow;
* behavior hiện tại;
* pattern tương tự;
* test hiện tại;
* Git history liên quan;
* boundary kiến trúc;
* blast radius.

Prompt:

```text
Investigate this issue without modifying files.

Return:
1. Current behaviour.
2. Relevant files and data flow.
3. Existing tests.
4. Most likely root cause.
5. Risks and unknowns.
6. Recommended verification strategy.
```

Không nên kéo dài exploration vô hạn. Mục tiêu là giảm bất định đủ để thực hiện bước tiếp theo.

## 8.4 Giai đoạn 4: Chọn độ sâu planning

### Không cần plan riêng

Khi:

* thay đổi nhỏ;
* file rõ ràng;
* test rõ;
* dễ rollback.

### Plan trong session

Khi:

* chạm vài file;
* có nhiều bước;
* cần giữ thứ tự.

### Execution plan được commit

Khi:

* task kéo dài nhiều session;
* nhiều người hoặc agent tham gia;
* có migration;
* có quyết định kiến trúc;
* cần audit;
* có khả năng thay đổi hướng.

Execution plan nên có:

```markdown
# Goal

# Current state

# Proposed design

# Files and interfaces

# Migration strategy

# Verification

# Risks

# Progress log

# Decision log

# Rollback
```

## 8.5 Giai đoạn 5: Implementation theo vertical slice

Không yêu cầu agent tạo toàn bộ hệ thống rồi mới test.

Một vertical slice có thể là:

```text
Schema
→ domain logic
→ interface
→ implementation
→ test
→ UI/API exposure
```

Sau mỗi slice:

```text
Run targeted validation
→ inspect diff
→ continue
```

## 8.6 Giai đoạn 6: Continuous verification

Trong khi làm:

* chạy test liên quan;
* chạy typecheck cho package;
* chạy formatter;
* kiểm tra schema;
* xác nhận UI hoặc API behavior.

Cuối task:

* chạy full verification phù hợp;
* kiểm tra `git diff`;
* kiểm tra file ngoài scope;
* kiểm tra generated file;
* kiểm tra migration;
* báo rõ test không thể chạy.

## 8.7 Giai đoạn 7: Self-review

Agent tự review trước khi giao:

```text
Review your own diff as a skeptical maintainer.

Check:
- requirement coverage;
- hidden regressions;
- unnecessary scope;
- missing error handling;
- authorization;
- race conditions;
- weak tests;
- dead code;
- documentation drift.

Fix clear defects, then report unresolved risks.
```

## 8.8 Giai đoạn 8: Independent review

Reviewer nên có fresh context và không được biết trước rằng implementation “đã đúng”.

Reviewer trả về finding có cấu trúc:

```text
Severity
Location
Scenario
Reason
Evidence
Minimal safe fix
```

## 8.9 Giai đoạn 9: Integration

Trước merge:

* deterministic checks pass;
* unresolved finding được xử lý;
* migration và rollback rõ;
* PR không chứa scope creep;
* commit history phù hợp chính sách;
* evidence được lưu trong PR.

## 8.10 Giai đoạn 10: Knowledge capture

Sau khi task hoàn thành:

```text
Lỗi một lần
→ sửa code.

Lỗi lặp lại
→ regression test.

Vi phạm kiến trúc
→ structural lint.

Thiếu hiểu biết
→ documentation.

Quy trình lặp lại
→ skill.

Hành động bắt buộc
→ hook.

Quyền quá rộng
→ sandbox hoặc permission rule.
```

---

# 9. Prompting và task specification

## 9.1 Prompt tốt không cần dài

Một prompt hiệu quả thường có:

```text
Outcome
Relevant location
Constraints
Acceptance criteria
Verification
```

Ví dụ:

```text
Fix duplicate webhook processing in the payments module.

Requirements:
- Preserve the existing public API.
- The same provider event ID must not be processed twice.
- Concurrent deliveries must also be safe.
- Add a regression test that fails before the fix.
- Do not change retry behaviour outside payments.

Run the targeted payment tests and typecheck.
Report any assumptions you could not verify.
```

## 9.2 Task contract đầy đủ

Dùng cho task lớn:

```markdown
## Outcome

Người dùng có thể chọn một payment method mặc định.

## Scope

- API set/get default method.
- Database constraint.
- UI selection.
- Tests.

## Non-goals

- Không thay đổi subscription flow.
- Không thêm payment provider mới.

## Constraints

- Giữ backward compatibility.
- Không thêm production dependency.
- Authorization phải được kiểm tra ở server.

## Acceptance criteria

- Chỉ một method mặc định trên mỗi account.
- Method phải thuộc account hiện tại.
- Concurrent updates không tạo trạng thái bất hợp lệ.
- Unit, integration và migration checks pass.

## Required evidence

- Commands đã chạy.
- Test results.
- File đã thay đổi.
- Assumptions.
- Residual risks.
```

## 9.3 Prompt theo hypothesis

Đối với bug khó:

```text
Do not start by changing code.

Produce up to three competing root-cause hypotheses.
For each hypothesis:
- supporting evidence;
- contradicting evidence;
- cheapest discriminating experiment.

Run the safest experiments first.
Only implement after one hypothesis has sufficient evidence.
```

Cách này hạn chế việc agent sửa theo giả thuyết đầu tiên.

## 9.4 Prompt cho refactor

```text
Refactor the notification routing module without changing observable behaviour.

Before editing:
- identify public and implicit contracts;
- list characterization tests;
- identify dependency boundaries.

Implement in small checkpoints.
After each checkpoint, run targeted tests.
Do not combine formatting or unrelated cleanup with the refactor.
```

## 9.5 Prompt cho review

```text
Review the diff as an adversarial maintainer.

Prioritize:
1. Incorrect behaviour.
2. Security and authorization.
3. Data loss or corruption.
4. Concurrency.
5. Backward compatibility.
6. Tests that do not prove the requirement.

Ignore subjective style preferences unless they create operational risk.
Do not modify code until findings are reported.
```

---

# 10. Context engineering và quản lý session

## 10.1 Một session cho một coherent outcome

Không dùng một session kéo dài cho nhiều nhiệm vụ không liên quan.

Nên giữ session khi:

* cùng outcome;
* cùng code path;
* lịch sử quyết định còn quan trọng;
* agent đang theo dõi một investigation.

Nên mở session mới khi:

* chuyển từ feature này sang feature khác;
* assumptions cũ không còn đúng;
* exploration đã hoàn tất và implementation cần context sạch;
* reviewer cần độc lập;
* command output làm context quá nhiễu.

Codex best practices khuyến nghị tổ chức thread theo một outcome mạch lạc. Claude Code hỗ trợ resume, branch/fork và compaction để điều khiển vòng đời context.

## 10.2 Context budget

Có thể chia context thành:

```text
Stable context
- repository instructions;
- architecture map;
- definition of done.

Task context
- issue;
- specification;
- relevant code.

Ephemeral context
- command output;
- logs;
- temporary hypotheses.
```

Không đưa ephemeral context vào instruction lâu dài.

## 10.3 Subagent như context firewall

Subagent phù hợp khi investigation cần đọc nhiều tài liệu hoặc log nhưng main agent chỉ cần kết luận.

Ví dụ:

```text
Main agent
→ asks docs researcher to verify framework behaviour
→ receives concise report with sources
→ keeps main context focused on implementation
```

Codex cho phép định nghĩa role subagent với model, reasoning effort, sandbox và instruction riêng. Claude Code custom subagents cũng có context riêng và tool access riêng.

## 10.4 Tóm tắt phải giữ quyết định, không giữ mọi chi tiết

Một context summary tốt nên chứa:

* goal;
* verified facts;
* files đã thay đổi;
* decision;
* test status;
* unresolved issue;
* next step.

Không cần giữ toàn bộ output của compiler hoặc log dài đã không còn liên quan.

---

# 11. Skills, commands, hooks, plugins và MCP

## 11.1 Khi nào dùng instruction, skill hay hook?

| Nhu cầu                             | Cơ chế                       |
| ----------------------------------- | ---------------------------- |
| Quy tắc luôn cần biết               | `AGENTS.md` hoặc `CLAUDE.md` |
| Quy trình nhiều bước tái sử dụng    | Skill                        |
| Shortcut cho một prompt thường dùng | Command                      |
| Điều bắt buộc xảy ra ở lifecycle    | Hook                         |
| Tích hợp sâu hoặc thêm capability   | Plugin                       |
| Kết nối hệ thống ngoài              | MCP                          |
| Hàm nội bộ đơn giản                 | Custom tool                  |

## 11.2 Skills

Skill nên đóng gói một workflow có:

* trigger rõ;
* input;
* thứ tự bước;
* reference;
* script;
* validation;
* output contract.

Ví dụ:

```text
skills/
└── database-migration/
    ├── SKILL.md
    ├── references/
    │   └── migration-policy.md
    └── scripts/
        └── validate-migration.sh
```

`SKILL.md`:

```markdown
---
name: database-migration
description: Create and validate backward-compatible database migrations
---

# Workflow

1. Read `references/migration-policy.md`.
2. Confirm current schema and supported deployment order.
3. Prefer expand-and-contract migration.
4. Create migration and rollback notes.
5. Run `scripts/validate-migration.sh`.
6. Report compatibility risks.
```

Codex skills đóng gói instruction, resource và script. Claude Code cũng hỗ trợ skills và plugin phân phối workflow. OpenCode tải skill theo nhu cầu thông qua `skill` tool thay vì đưa toàn bộ nội dung skill vào prompt ngay từ đầu.

## 11.3 Commands

Command phù hợp cho shortcut có chủ đích:

```text
/review-diff
/test-package payments
/prepare-release
/triage-ci
```

OpenCode hỗ trợ custom command bằng file Markdown trong `.opencode/commands/`, có arguments, shell output và file reference.

Command khác skill:

```text
Command
→ người dùng chủ động gọi.

Skill
→ agent có thể tự chọn khi task phù hợp.
```

## 11.4 Hooks

Các use case tốt:

* chặn đọc `.env`;
* chặn command nguy hiểm;
* format file sau edit;
* scan secret trước commit;
* log tool call;
* yêu cầu validation trước khi agent dừng;
* gửi notification;
* giới hạn thao tác theo directory.

Hooks không nên chứa business logic phức tạp khó kiểm tra.

Codex và Claude Code đều có lifecycle hooks. Codex lưu ý nhiều command hook khớp cùng event có thể chạy đồng thời; hook từ nguồn không được quản lý phải được review trước khi tin cậy.

## 11.5 Plugins

Plugin phù hợp khi cần:

* phân phối nhiều skill;
* thêm tool;
* thêm hook;
* tích hợp hệ thống nội bộ;
* thêm command;
* quản lý config dùng chung;
* xây policy cho tổ chức.

Plugin chạy code nên được xem như dependency có quyền cao:

* pin version;
* review source;
* kiểm tra transitive dependency;
* chỉ cài từ nguồn tin cậy;
* không tự động update trong môi trường nhạy cảm.

OpenCode plugins có thể thêm tool, hook và integration. Codex plugins có thể đóng gói skill, MCP server, hook và scheduled task template.

## 11.6 MCP

MCP nên được dùng để cung cấp capability có schema rõ:

* issue tracker;
* documentation;
* error monitoring;
* database metadata;
* design system;
* browser automation;
* deployment status;
* feature flags.

Codex hỗ trợ MCP và có thể tự chạy dưới dạng MCP server để được gọi từ một agent orchestration khác. OpenCode và Claude Code cũng hỗ trợ MCP server để mở rộng tool access.

Không nên kết nối mọi MCP server vào mọi session. Mỗi tool thêm vào:

* tăng bề mặt prompt;
* tăng khả năng agent chọn nhầm;
* tăng rủi ro prompt injection;
* tăng permission surface;
* tăng chi phí discovery.

Nguyên tắc:

```text
Chỉ expose tool cần cho task hoặc agent role.
```

---

# 12. Subagent, multi-agent và chạy song song

## 12.1 Subagent không đồng nghĩa agent team

### Subagent

* được tạo bởi parent;
* có context riêng;
* thực hiện nhiệm vụ giới hạn;
* trả kết quả về parent;
* thường không cần người dùng tương tác trực tiếp.

### Agent team

* nhiều agent độc lập;
* có task coordination;
* có thể giao tiếp ngang hàng;
* thường có lead hoặc orchestrator;
* coordination overhead cao hơn.

## 12.2 Use case tốt cho subagent

* nghiên cứu documentation;
* tìm root cause;
* review security;
* phân tích test coverage;
* đọc log;
* tìm pattern trong monorepo;
* review một diff;
* xác minh API theo phiên bản.

## 12.3 Use case tốt cho chạy song song

```text
Frontend investigation
|| Backend investigation
|| Test strategy
```

Hoặc:

```text
Agent A: implement package A
Agent B: implement package B
Agent C: update independent documentation
```

Điều kiện:

* ownership không chồng lấn;
* interface đã được xác định;
* mỗi agent có worktree riêng;
* có merge strategy;
* có integration test.

## 12.4 Use case kém

```text
Ba agent cùng sửa một file trung tâm.
```

```text
Agent B cần output chưa tồn tại của Agent A.
```

```text
Task quá nhỏ nhưng tạo năm agent.
```

## 12.5 Worktree strategy

Mỗi task chỉnh code song song nên có:

```text
task-id
branch
worktree
session
owner
status
required checks
```

Claude Code hỗ trợ trực tiếp:

```bash
claude --worktree feature-auth
```

và cho phép subagent dùng `isolation: worktree`.

Với Codex CLI hoặc OpenCode, có thể tạo worktree bên ngoài:

```bash
git worktree add ../project-feature-auth -b agent/feature-auth
cd ../project-feature-auth
codex
```

hoặc:

```bash
opencode
```

## 12.6 Orchestration theo dependency graph

Không phân task theo danh sách ngẫu nhiên. Hãy xây DAG:

```text
Schema
├── Backend implementation
│   └── Integration tests
└── Client types
    └── Frontend implementation

All branches
└── End-to-end verification
```

Agent chỉ bắt đầu node khi dependency cần thiết đã ổn định.

## 12.7 Parallelism-last

Thứ tự triển khai đúng:

```text
Single-agent task reliability
→ deterministic verification
→ worktree isolation
→ bounded subagents
→ parallel independent tasks
→ agent teams
→ continuous orchestration
```

Multi-agent không chữa được repository thiếu documentation hoặc test. Nó chỉ nhân số lượng luồng bất định.

---

# 13. Kiểm thử, verification và evidence

## 13.1 Verification ladder

Từ rẻ đến đắt:

```text
Format
→ Static analysis
→ Typecheck
→ Unit tests
→ Contract tests
→ Integration tests
→ End-to-end tests
→ Visual/browser verification
→ Staging validation
→ Production observation
```

Không phải task nào cũng cần toàn bộ ladder. Agent phải biết level nào phù hợp.

## 13.2 Targeted trước, full sau

Trong quá trình triển khai:

```text
targeted test
→ package test
→ full suite
```

Chạy full suite sau mọi edit có thể quá chậm. Chỉ chạy test nhỏ có thể bỏ sót regression.

## 13.3 Regression-first cho bug

Workflow:

```text
Reproduce
→ encode failure as test
→ confirm test fails for correct reason
→ implement fix
→ confirm test passes
→ run surrounding suite
```

Không phải mọi bug đều dễ viết test trước. Khi không thể, cần ghi rõ cách tái tạo và evidence thay thế.

## 13.4 Characterization test cho refactor

Trước refactor:

* ghi lại observable behavior;
* thêm test cho behavior chưa được cover;
* không thay đổi behavior và structure cùng lúc nếu không cần.

## 13.5 UI verification

Đối với frontend:

* chạy app;
* sử dụng browser automation;
* kiểm tra console;
* kiểm tra network;
* kiểm tra responsive state;
* chụp screenshot hoặc video trước/sau khi phù hợp;
* kiểm tra keyboard và accessibility cơ bản.

MCP browser hoặc Playwright có thể đưa browser vào agent loop; Codex documentation liệt kê Playwright và Chrome Developer Tools như các MCP integration tiêu biểu.

## 13.6 Evidence contract

Agent handoff nên có:

```markdown
## Summary

## Files changed

## Commands executed

| Command | Result |
|---|---|
| `pnpm test payments` | Passed |
| `pnpm typecheck` | Passed |

## Behaviour verified

## Assumptions

## Unverified items

## Residual risks

## Rollback notes
```

Không chấp nhận:

```text
Everything should work.
```

## 13.7 Deterministic gate và agentic advisory

### Deterministic gate

Có thể block merge:

* compile;
* test;
* typecheck;
* lint;
* schema validation;
* security scan;
* license policy;
* generated file check.

### Agentic advisory

Không nên tự động block mà chưa đánh giá false positive:

* semantic bug finding;
* architecture concern;
* test quality;
* product ambiguity;
* maintainability;
* possible performance issue.

### Agentic remediation

Agent có thể:

* tạo patch;
* thêm test;
* phân tích CI;
* cập nhật docs;
* mở PR.

Nhưng merge tự động chỉ nên áp dụng cho scope hẹp, dễ rollback và đã qua deterministic gate.

---

# 14. Review code bằng agent

## 14.1 Review phải độc lập

Implementation agent có thể bị neo vào giả định của chính nó.

Nên dùng:

* session mới;
* subagent reviewer;
* model khác;
* harness khác;
* cloud PR reviewer.

Điều quan trọng là độc lập về context, không nhất thiết độc lập về vendor.

## 14.2 Review theo chuyên môn

Thay vì một reviewer chung, có thể dùng:

```text
Correctness reviewer
Security reviewer
Migration reviewer
Test reviewer
Performance reviewer
```

Không chạy tất cả cho mọi PR. Chọn theo risk profile.

## 14.3 Finding phải tái tạo được

Finding tốt:

```text
High — Authorization bypass

File: src/api/documents.ts
Scenario:
A user can pass another workspace ID in the request body.

Reason:
The handler validates document ID but never checks the workspace
against the authenticated principal.

Reproduction:
Create a document in workspace B, then request it using a user from A.

Minimal fix:
Resolve workspace from the authenticated principal rather than body input.
Add an integration test across two workspaces.
```

Finding kém:

```text
This code might have security issues.
```

## 14.4 Đo chất lượng reviewer

Theo dõi:

```text
Valid findings
False positives
Duplicate findings
Defects missed
Time to triage
Cost per accepted finding
Severity distribution
```

Không đánh giá reviewer bằng số lượng comment.

---

# 15. Bảo mật, sandbox và permission

## 15.1 Mô hình đe dọa

Coding agent có thể:

* đọc source code;
* đọc file nhạy cảm;
* chạy binary;
* cài package;
* truy cập network;
* gọi API;
* sử dụng credential;
* tạo commit;
* sửa CI;
* gửi dữ liệu ra ngoài.

Rủi ro đến từ:

* model mắc lỗi;
* prompt không rõ;
* malicious repository content;
* prompt injection trong issue, tài liệu hoặc webpage;
* package độc hại;
* MCP server độc hại;
* credential quá rộng;
* approval fatigue;
* command injection;
* compromised plugin.

## 15.2 Sandbox trước approval

Approval dialog không phải boundary mạnh. Người dùng có xu hướng chấp nhận yêu cầu lặp lại.

Anthropic công bố rằng permission prompt đơn lẻ không đủ tin cậy trong thực tế và mô tả việc dùng OS-level sandbox để giảm quyền filesystem và network, qua đó giảm đáng kể số prompt cần thiết.

Thiết kế tốt:

```text
Safe action
→ chạy tự động trong sandbox.

Sensitive action
→ prompt hoặc policy evaluation.

Dangerous action
→ block bằng infrastructure.
```

## 15.3 Principle of least privilege

Agent chỉ nên có:

* directory cần thiết;
* command cần thiết;
* network domain cần thiết;
* credential có scope nhỏ;
* token sống trong thời gian ngắn;
* quyền Git tối thiểu;
* read-only access khi chỉ điều tra.

## 15.4 Permission profile theo vai trò

### Explorer

```text
read: allow
search: allow
git diff/log: allow
edit: deny
network: limited
```

### Implementer

```text
read: allow
edit workspace: allow
test/build: allow
network: ask hoặc allowlist
git push: ask
```

### Reviewer

```text
read: allow
edit: deny
test: allow
external write: deny
```

### Release agent

```text
read: allow
build: allow
publish: deny hoặc human approval
```

## 15.5 Bảo vệ secret

* không đặt secret trong prompt;
* chặn `.env`, keychain dump và credential directory;
* dùng secret manager;
* cấp token ngắn hạn;
* tránh đưa command output chứa secret vào transcript;
* scan diff;
* rotate credential khi nghi ngờ lộ;
* không để agent tự tạo PAT rộng.

## 15.6 Network control

Domain allowlist không tự động an toàn. Một domain hợp lệ vẫn có thể cung cấp endpoint upload hoặc chứa nội dung prompt injection.

Cần xem xét:

```text
Domain
Method
Path
Request body
Credential
Response provenance
Upload capability
```

## 15.7 MCP và plugin trust

Trước khi cài:

* xác định publisher;
* review capability;
* xem tool schema;
* kiểm tra nơi gửi dữ liệu;
* pin version;
* xem hook hoặc executable;
* chạy trong môi trường thử nghiệm;
* không cấp production credential mặc định.

## 15.8 Repository không đáng tin cậy

Khi mở repository lạ:

* không bật project hooks ngay;
* không chạy install script tự động;
* không cấp network;
* không đọc credential cá nhân;
* dùng container hoặc VM;
* xem instruction file và config như code không đáng tin.

Codex có project trust model và bỏ qua project-local `.codex` config, hook và rule khi project bị đánh dấu không tin cậy.

---

# 16. Tích hợp GitHub, CI/CD và automation

## 16.1 Agent trong pull request workflow

Một flow thực dụng:

```text
Issue
→ agent triage
→ human confirms scope
→ isolated implementation
→ agent opens PR
→ deterministic CI
→ agent review
→ human decision
→ merge
```

## 16.2 Agent trong GitHub Actions

OpenCode cung cấp GitHub integration chạy trong Actions runner, có thể phản hồi issue hoặc PR comment, tạo branch và mở PR. Workflow có thể được kích hoạt từ issue comment, PR event, schedule hoặc manual dispatch.

Codex hỗ trợ non-interactive execution, GitHub Action và các workflow tích hợp trong hệ sinh thái Codex.

Claude Code có headless mode và Agent SDK để đưa agent vào automation hoặc ứng dụng nội bộ.

## 16.3 Không chạy agent với quyền GitHub quá rộng

Workflow review chỉ cần:

```yaml
permissions:
  contents: read
  pull-requests: read
```

Workflow tạo PR có thể cần:

```yaml
permissions:
  contents: write
  pull-requests: write
```

Không dùng token quản trị tổ chức cho một job thông thường.

## 16.4 Automation ladder

### Cấp 1 — Advisory

* review PR;
* phân tích CI;
* tóm tắt issue;
* tìm documentation drift.

### Cấp 2 — Drafting

* tạo patch;
* tạo test;
* mở draft PR;
* đề xuất dependency update.

### Cấp 3 — Bounded execution

* tự sửa lint;
* cập nhật generated file;
* nâng patch dependency;
* cập nhật docs theo schema.

### Cấp 4 — Autonomous integration

* merge;
* publish;
* deploy;
* thay đổi infrastructure.

Cấp 4 chỉ phù hợp khi:

* scope có thể chứng minh máy móc;
* rollback tự động;
* blast radius thấp;
* lịch sử eval tốt;
* audit đầy đủ.

## 16.5 Scheduled maintenance

Agent có thể chạy định kỳ để:

* tìm stale documentation;
* rà soát TODO;
* phát hiện dependency lỗi thời;
* kiểm tra flaky test;
* cập nhật quality score;
* tìm architecture violation;
* phân loại issue;
* tổng hợp error trend.

Không nên để scheduled agent tạo PR lớn. Mỗi PR nên nhỏ, có một mục tiêu và dễ review.

---

# 17. Workflow cho từng loại công việc

## 17.1 Khám phá codebase mới

```text
1. Đọc README và instruction.
2. Xác định entry point.
3. Lập bản đồ package và domain.
4. Tìm command build/test.
5. Xác định data flow chính.
6. Đọc một feature end-to-end.
7. Tóm tắt architecture và unknowns.
```

Prompt:

```text
Build a repository map without modifying files.

Cover:
- system purpose;
- runtime entry points;
- major domains;
- data storage;
- external integrations;
- test strategy;
- deployment path;
- high-risk areas;
- recommended reading order.
```

## 17.2 Fix bug

```text
Report
→ reproduce
→ hypotheses
→ discriminating test
→ regression test
→ fix
→ surrounding verification
→ root-cause summary
```

## 17.3 Xây feature

```text
Outcome
→ user flow
→ architecture impact
→ vertical slices
→ implementation
→ end-to-end verification
→ docs and migration
```

## 17.4 Refactor

```text
Characterize
→ define invariant
→ isolate mechanical transformation
→ run tests continuously
→ compare behavior
→ remove compatibility layer
```

## 17.5 Migration dữ liệu

```text
Current schema
→ compatibility window
→ expand
→ dual-read/write nếu cần
→ backfill
→ verify
→ contract
→ rollback
```

Không giao toàn bộ migration production cho một coding agent không có review.

## 17.6 Nâng cấp dependency

```text
Read release notes
→ identify breaking changes
→ update lockfile
→ compile
→ targeted migration
→ full tests
→ runtime smoke test
→ document risk
```

Dùng subagent documentation researcher để xác minh API theo phiên bản.

## 17.7 Frontend từ thiết kế

```text
Inspect design
→ identify components/tokens
→ map states
→ implement structure
→ visual check
→ interaction check
→ responsive/accessibility check
```

## 17.8 CI failure

```text
Collect failing job
→ classify deterministic/flaky/environmental
→ reproduce locally
→ isolate first causal failure
→ patch
→ rerun narrow job
→ rerun dependent jobs
```

## 17.9 Incident investigation

Agent có thể:

* đọc log;
* lập timeline;
* so sánh deployment;
* tìm commit nghi ngờ;
* đề xuất hypothesis;
* chuẩn bị rollback hoặc patch.

Agent không nên tự ý:

* sửa production;
* xóa dữ liệu;
* rotate credential;
* gửi public incident communication.

---

# 18. Đo lường hiệu quả và xây dựng eval

## 18.1 Không đo bằng số dòng code

Số dòng code có thể tăng cùng technical debt.

Các chỉ số tốt hơn:

```text
Time to verified change
Accepted change rate
Human intervention count
Rework rate
Escaped defect rate
Review finding precision
Cost per accepted task
Context/token usage
Rollback rate
Mean time to recovery
```

## 18.2 Task corpus

Tạo bộ task lịch sử đại diện:

* bug nhỏ;
* feature trung bình;
* refactor;
* test addition;
* dependency upgrade;
* migration;
* documentation;
* security fix;
* frontend.

Mỗi task có:

```text
Input
Expected behaviour
Allowed scope
Required checks
Reference solution hoặc evaluator
```

## 18.3 So sánh agent công bằng

Giữ ổn định:

* repository revision;
* environment;
* instruction;
* credential;
* timeout;
* verification;
* task prompt.

So sánh:

* model;
* harness;
* permission;
* skill set;
* planning strategy;
* reviewer strategy.

## 18.4 Pass/fail nhiều lớp

```text
Build pass
Test pass
Behaviour pass
Scope pass
Security pass
Maintainability pass
Human acceptance
```

Một patch compile được chưa chắc đúng.

## 18.5 Theo dõi false confidence

Ghi nhận trường hợp:

* agent nói đã chạy test nhưng không chạy;
* test pass nhưng không cover requirement;
* agent bỏ qua warning;
* agent tạo mock làm test vô nghĩa;
* agent sửa test để khớp implementation sai;
* agent không báo phần chưa kiểm chứng.

## 18.6 A/B workflow

Ví dụ:

```text
Workflow A:
Single implementation agent + CI.

Workflow B:
Implementation agent + fresh-context reviewer + CI.
```

Đo:

* defect;
* cost;
* latency;
* review effort.

Không mặc định rằng nhiều agent tốt hơn.

---

# 19. Quản trị coding agent trong đội nhóm

## 19.1 Shared configuration

Commit vào repository:

* project instruction;
* hooks đã review;
* permission baseline;
* skills;
* command;
* agent role;
* verification script;
* architecture document.

Không commit:

* personal credential;
* machine-specific path;
* private preference;
* local secret;
* experimental override chưa review.

Claude Code settings phân biệt project scope dùng chung với local scope dành cho override máy cá nhân.

## 19.2 Ownership

Nên có owner cho:

```text
Agent instructions
Skills
Hooks
MCP servers
Security policy
Evaluation corpus
CI automation
Architecture rules
```

Không để configuration agent trở thành vùng không ai chịu trách nhiệm.

## 19.3 Change management

Thay đổi hook, permission hoặc MCP có thể có blast radius lớn hơn thay đổi source code thông thường.

PR cho agent infrastructure nên trả lời:

* capability mới là gì;
* dữ liệu nào được truy cập;
* side effect nào có thể xảy ra;
* rollback thế nào;
* đã test bằng task nào;
* ai sở hữu.

## 19.4 Training kỹ sư

Kỹ sư cần học:

* viết outcome và acceptance criteria;
* đọc agent trace;
* đánh giá evidence;
* thiết kế test;
* phân loại risk;
* quản lý context;
* kiểm soát permission;
* xây skill;
* debug harness;
* phát hiện prompt injection.

## 19.5 Không biến agent thành cách né review

Agent-generated code vẫn là code của đội nhóm.

Mọi thay đổi phải có:

* ownership;
* review standard;
* test standard;
* security standard;
* audit trail.

---

# 20. Lộ trình triển khai thực tế

## Giai đoạn 1 — Chuẩn hóa repository

Mục tiêu:

```text
Agent có thể setup, tìm code và chạy validation mà không đoán.
```

Thực hiện:

* tạo `AGENTS.md`;
* tạo `CLAUDE.md`;
* chuẩn hóa build/test command;
* thêm `scripts/verify`;
* tài liệu architecture;
* sửa error message;
* đảm bảo clean checkout chạy được.

## Giai đoạn 2 — Verified single-agent workflow

Mục tiêu:

```text
Một agent hoàn thành task nhỏ và trung bình với evidence ổn định.
```

Thực hiện:

* task template;
* risk classification;
* targeted test;
* evidence contract;
* fresh-context review cho task rủi ro;
* metric cơ bản.

## Giai đoạn 3 — Skills và hooks

Mục tiêu:

```text
Quy trình lặp lại được đóng gói; invariant quan trọng được enforcement.
```

Thực hiện:

* release skill;
* migration skill;
* PR review skill;
* formatter hook;
* secret hook;
* stop validation hook;
* architecture lint.

## Giai đoạn 4 — Isolation và parallel work

Mục tiêu:

```text
Nhiều task độc lập chạy mà không xung đột.
```

Thực hiện:

* worktree wrapper;
* branch naming;
* task registry;
* environment bootstrap;
* integration agent hoặc merge owner.

## Giai đoạn 5 — CI automation

Mục tiêu:

```text
Agent xử lý triage, review và draft remediation trong CI.
```

Thực hiện:

* PR review advisory;
* CI failure triage;
* issue classification;
* scheduled documentation maintenance;
* draft PR automation.

## Giai đoạn 6 — Evaluated autonomy

Mục tiêu:

```text
Autonomy được cấp dựa trên dữ liệu.
```

Thực hiện:

* task corpus;
* accepted-change rate;
* rollback;
* cost;
* false positive;
* permission tuning;
* auto-merge cho task cực hẹp.

---

# 21. Mẫu cấu trúc và cấu hình tham khảo

## 21.1 `AGENTS.md`

```markdown
# Repository guide

## Purpose

This repository contains the API and web application for Example.

## Start here

- Architecture: `ARCHITECTURE.md`
- Development: `docs/development/local-setup.md`
- Testing: `docs/development/testing.md`
- Active plans: `docs/plans/active/`

## Structure

- `apps/api`: HTTP API
- `apps/web`: Web client
- `packages/domain`: Domain logic
- `packages/db`: Persistence implementation
- `packages/testing`: Shared test utilities

## Architecture rules

- Domain code must not import framework or database packages.
- HTTP handlers must call application services.
- Persistence is accessed through repository interfaces.
- Validate untrusted data at system boundaries.

## Commands

- Bootstrap: `./scripts/bootstrap`
- Targeted test: `./scripts/test-targeted <package>`
- Full verification: `./scripts/verify`
- Architecture check: `./scripts/check-architecture`

## Working agreement

- Keep changes within the requested scope.
- Do not add production dependencies unless required by the task.
- For bug fixes, add a regression test when practical.
- Do not edit generated files directly.
- Do not modify public APIs without documenting compatibility.

## Completion

Before handing off:

1. Review `git diff`.
2. Run the appropriate targeted tests.
3. Run `./scripts/verify` for non-trivial changes.
4. Report commands, results, assumptions and remaining risks.
```

## 21.2 `CLAUDE.md`

```markdown
@AGENTS.md

# Claude Code notes

- Use read-only exploration before changing unfamiliar subsystems.
- Use a worktree for parallel implementation tasks.
- Use specialized subagents for documentation and security research.
- Treat hooks and project settings as executable code that must be trusted.
```

Trong thực tế, có thể import một tài liệu vendor-neutral thay vì import trực tiếp `AGENTS.md`, tùy cách tổ chức dự án.

## 21.3 `opencode.json`

```json
{
  "$schema": "https://opencode.ai/config.json",
  "instructions": [
    "AGENTS.md",
    "ARCHITECTURE.md",
    "docs/development/*.md"
  ],
  "permission": {
    "read": "allow",
    "glob": "allow",
    "grep": "allow",
    "list": "allow",
    "edit": "ask",
    "external_directory": "deny",
    "webfetch": "ask",
    "websearch": "ask"
  }
}
```

Đây là baseline minh họa. Permission thực tế cần điều chỉnh theo agent role và repository. OpenCode hỗ trợ các permission key theo tool và giá trị `allow`, `ask`, `deny`.

## 21.4 Skill review

```markdown
---
name: pr-review
description: Review a pull request for correctness, security and regression risk
---

# Procedure

1. Read the task or issue.
2. Inspect the complete diff.
3. Identify affected contracts and call sites.
4. Run targeted checks if available.
5. Report only reproducible findings.

# Finding format

- Severity
- File and location
- Scenario
- Why it fails
- Evidence
- Smallest safe fix

Do not report subjective style preferences.
Do not modify code unless explicitly asked.
```

## 21.5 Verification script

```bash
#!/usr/bin/env bash

set -euo pipefail

echo "Checking formatting..."
pnpm format:check

echo "Running static analysis..."
pnpm lint

echo "Running typecheck..."
pnpm typecheck

echo "Checking architecture..."
pnpm check:architecture

echo "Running tests..."
pnpm test

echo "Checking Git whitespace..."
git diff --check

echo "Verification completed successfully."
```

Script nên:

* fail fast;
* có output rõ;
* có exit code chính xác;
* không yêu cầu tương tác;
* chạy giống nhau trên local và CI.

## 21.6 Task template

```markdown
# Outcome

# Context

# Scope

# Non-goals

# Constraints

# Acceptance criteria

# Verification

# Required evidence

# Risk classification
```

## 21.7 Pull request template

```markdown
## Outcome

## Implementation

## Evidence

| Check | Result |
|---|---|
| Targeted tests | |
| Full verification | |
| Manual or UI verification | |

## Risk

## Migration and rollback

## Agent notes

- Agent/harness used:
- Assumptions:
- Unverified items:
```

---

# 22. Các anti-pattern cần tránh

## 22.1 Prompt-and-pray

```text
Build the entire feature.
```

Không scope, không constraint, không validation.

## 22.2 Một instruction file khổng lồ

Hậu quả:

* chiếm context;
* rule xung đột;
* stale;
* agent không biết phần nào quan trọng;
* khó ownership.

## 22.3 Full access để tránh approval

Đây là cách xử lý triệu chứng thay vì sửa permission architecture.

## 22.4 Agent tự chứng nhận

```text
Agent viết code
→ agent nói code đúng
→ merge.
```

Phải có deterministic evidence hoặc independent review.

## 22.5 Multi-agent theatre

Tạo nhiều agent nhưng:

* không decomposition;
* không ownership;
* không worktree;
* không integration plan.

## 22.6 Giant diff

Một PR đồng thời:

* feature;
* refactor;
* formatting;
* dependency update;
* file rename.

Agent review và human review đều khó xác định nguyên nhân regression.

## 22.7 Blind MCP expansion

Kết nối hàng chục server làm tăng tool noise và attack surface.

## 22.8 Test laundering

Agent thay đổi test để implementation sai vẫn pass.

Review phải kiểm tra:

* test có chứng minh requirement không;
* assertion có đủ mạnh không;
* mock có che mất behavior không;
* test có fail trước fix không.

## 22.9 Context hoarding

Giữ một session qua quá nhiều task vì sợ mất lịch sử. Kết quả là assumption cũ và command output lấn át task mới.

## 22.10 Copy-paste agent output không kiểm tra

Code, command, config và recommendation đều phải được xem như output của một kỹ sư chưa biết đầy đủ hệ thống.

## 22.11 Hard-code model strategy

Tên model và capability thay đổi nhanh. Workflow nên mô tả role:

```text
Fast model
Strong reasoning model
Reviewer model
Low-cost background model
```

thay vì gắn toàn bộ quy trình vào một tên model cố định.

## 22.12 Tự động hóa trước khi ổn định

Không chuyển một workflow thủ công nhiều lỗi thành scheduled automation. Trước tiên cần:

* task rõ;
* deterministic checks;
* failure handling;
* rollback;
* eval;
* permission tối thiểu.

---

# 23. Kết luận

Phát triển phần mềm bằng Claude Code, Codex CLI, OpenCode và các coding agent hiện đại không phải việc thay IDE bằng một cửa sổ chat mới.

Đó là việc thiết kế lại hệ thống sản xuất phần mềm:

```text
Repository
→ trở thành knowledge base.

Tests và linters
→ trở thành feedback language.

Sandbox và permissions
→ trở thành control plane.

Skills và hooks
→ trở thành process automation.

Worktrees
→ trở thành isolation unit.

Task run
→ trở thành execution unit.

Evidence
→ trở thành handoff contract.

Evals
→ trở thành cơ sở cấp autonomy.
```

Workflow tiên tiến nhất không phải workflow có nhiều agent nhất, prompt dài nhất hoặc model đắt nhất.

Workflow tốt nhất là workflow:

1. làm cho mục tiêu dễ hiểu;
2. làm cho repository dễ điều hướng;
3. làm cho hành vi đúng dễ kiểm chứng;
4. làm cho hành vi sai khó thực hiện;
5. làm cho lỗi dễ quan sát;
6. làm cho thay đổi dễ đảo ngược;
7. làm cho tri thức rút ra từ lỗi được tích lũy;
8. chỉ tăng autonomy sau khi có dữ liệu chứng minh.

Có thể tổng kết bằng công thức tư duy:

```text
Agent reliability
≈
Intent clarity
× Repository legibility
× Feedback quality
× Verification strength
× Containment
× Recovery capability
──────────────────────────────
Context noise
× Coordination overhead
× Uncontrolled side effects
```

Đây không phải công thức toán học, mà là một mô hình để định hướng đầu tư.

Trong giai đoạn hiện tại, thứ tự ưu tiên hợp lý cho hầu hết cá nhân và đội nhóm là:

```text
1. Chuẩn hóa repository.
2. Tạo verification script.
3. Viết instruction ngắn và có cấu trúc.
4. Thiết lập permission chặt.
5. Hoàn thiện single-agent workflow.
6. Đóng gói quy trình thành skills và hooks.
7. Thêm independent review.
8. Đo lường bằng task corpus.
9. Dùng worktree và subagent.
10. Chỉ sau đó triển khai multi-agent và automation dài hạn.
```

Nguyên tắc cuối cùng:

> Coding agent tốt không phải agent không bao giờ mắc lỗi. Đó là agent hoạt động trong một hệ thống khiến lỗi bị phát hiện sớm, bị giới hạn phạm vi, có thể phục hồi nhanh và được chuyển hóa thành một cải tiến lâu dài của repository.
