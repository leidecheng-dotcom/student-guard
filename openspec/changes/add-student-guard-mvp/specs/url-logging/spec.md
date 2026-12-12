# Spec Delta

## Purpose

定义学生模式的网址记录契约：周期采集浏览器访问网址、去重入库、密码保护查看、保留期自动清理与导出，供监护人了解上网历史。

## ADDED Requirements

### Requirement: 周期采集网址
启用网址记录时，系统 SHALL 按可配置间隔采集浏览器访问网址，每条记录包含 url、标题、访问时间与浏览器来源。

#### Scenario: 访问网页后留痕
- **WHEN** 网址记录启用且用户在 Chrome/Edge 访问了一个网页
- **THEN** 系统 MUST 在下一采集周期内入库一条含 url/标题/时间/浏览器的记录

### Requirement: 网址去重
系统 SHALL 对同一 url 与同一访问批次去重，避免重复记录同一次访问。

#### Scenario: 重复访问不重复入库
- **WHEN** 同一 url 的同一访问批次被多次采集
- **THEN** 系统 MUST 仅保留一条记录

### Requirement: 网址查看与过滤
系统 SHALL 在密码保护下按时间倒序展示网址记录，并支持按日期与关键词过滤。

#### Scenario: 按关键词过滤
- **WHEN** 监护人在查看器输入关键词
- **THEN** 系统 MUST 仅展示 url 或标题匹配该关键词的记录

### Requirement: 保留期自动清理
系统 SHALL 按可配置保留天数自动删除过期网址记录。

#### Scenario: 过期记录被清理
- **WHEN** 某网址记录超出保留天数
- **THEN** 系统 MUST 删除该记录

### Requirement: 网址导出
系统 SHALL 支持将网址记录导出为文本或 CSV 文件。

#### Scenario: 导出含记录
- **WHEN** 监护人触发导出
- **THEN** 系统 MUST 生成含当前记录的文件

### Requirement: 黑名单网址实时阻断
学生模式且启用网址过滤时，系统 SHALL 将网址黑名单域名通过 hosts sinkhole（解析到回环地址）实时阻断，HTTP/HTTPS 均生效；家长模式或关闭过滤时 SHALL 清除托管 hosts 段，保留用户原有 hosts。

#### Scenario: 黑名单域名被阻断
- **WHEN** 学生模式启用过滤且黑名单含某域名，浏览器访问该域名
- **THEN** 该域名 MUST 解析到回环地址而无法加载

#### Scenario: 家长模式恢复
- **WHEN** 切换到家长模式
- **THEN** 系统 MUST 移除托管 hosts 段，恢复正常解析