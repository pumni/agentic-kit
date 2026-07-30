# Agent Operating Guide

## Nguyên tắc

1. Một session tập trung vào một coherent outcome.
2. Explore đủ để giảm bất định, không đọc toàn repo theo thói quen.
3. Mọi claim về correctness phải đi kèm evidence.
4. Không tự mở rộng scope hoặc quyền.
5. Ưu tiên thay đổi nhỏ, reversible và reviewable.
6. Dùng deterministic checks cho invariant máy móc.
7. Dùng reviewer độc lập cho thay đổi rủi ro.
8. Chỉ dùng parallel write khi ownership tách biệt.

## Task classification

| Level | Ví dụ | Workflow |
|---|---|---|
| A | typo, docs, test nhỏ | direct edit + targeted check |
| B | feature/bug thông thường | explore + brief plan + verify |
| C | auth, payment, migration, public API | versioned plan + isolation + independent review |
| D | production, publish, delete, IAM | agent prepares; controlled executor performs |

## Handoff contract

Mọi handoff phải chứa:

- summary;
- files changed;
- commands and results;
- behaviour verified;
- assumptions;
- unverified items;
- residual risk;
- rollback notes.
