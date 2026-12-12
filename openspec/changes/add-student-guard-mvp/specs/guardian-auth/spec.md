# Spec Delta

## Purpose

定义监护人认证契约：密码哈希存储、管理面板与记录查看器前的门禁校验，确保学生无法自行更改规则或查看/清除记录。

## ADDED Requirements

### Requirement: 密码哈希存储
系统 SHALL 以哈希形式存储监护人密码，MUST NOT 明文持久化密码。

#### Scenario: 设置密码
- **WHEN** 监护人设置或修改密码
- **THEN** 系统 MUST 仅持久化其哈希值

### Requirement: 面板门禁
系统 SHALL 在显示管理面板前校验监护人密码，校验失败 MUST NOT 展示面板。

#### Scenario: 错误密码拒绝
- **WHEN** 调出管理面板时输入错误密码
- **THEN** 系统 MUST 拒绝展示面板并提示重试

#### Scenario: 正确密码放行
- **WHEN** 调出管理面板时输入正确密码
- **THEN** 系统 MUST 展示管理面板

### Requirement: 查看器门禁
系统 SHALL 在打开网址记录与截屏浏览器前同样校验监护人密码。

#### Scenario: 查看记录需密码
- **WHEN** 尝试打开网址或截屏查看器
- **THEN** 系统 MUST 先要求密码校验通过