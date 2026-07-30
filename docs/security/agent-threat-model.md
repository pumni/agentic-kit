# Agent Threat Model

## Assets

- source code and proprietary data;
- developer credentials;
- customer data;
- CI/CD authority;
- package publishing rights;
- cloud and production access.

## Untrusted inputs

- repository content;
- issue and PR text;
- logs;
- webpages;
- package metadata;
- MCP/plugin output;
- generated code;
- pasted commands.

## Threats

- prompt injection;
- secret exfiltration;
- destructive command;
- malicious dependency;
- unauthorized external side effect;
- privilege escalation;
- poisoned hook/plugin;
- data corruption;
- false evidence.

## Controls

- sandbox/container;
- read-only roles;
- deny rules;
- network restriction;
- short-lived scoped credentials;
- reviewed hooks/plugins;
- deterministic CI;
- audit log;
- independent review;
- rollback and backups.

## Residual risk

Permission configuration is not a substitute for OS/infrastructure isolation.
