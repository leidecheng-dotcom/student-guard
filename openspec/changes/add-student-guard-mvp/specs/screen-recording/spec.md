# Spec Delta

## Purpose

定义学生模式的定时截屏契约：按间隔抓取全屏存图、索引入库、密码保护浏览与保留期自动清理，为监护人提供屏幕留痕。

## ADDED Requirements

### Requirement: 定时截屏
启用截屏时，系统 SHALL 按可配置间隔抓取全屏并保存为 JPEG，间隔 MUST NOT 小于 60 秒。

#### Scenario: 按间隔生成截屏
- **WHEN** 截屏启用且达到设定间隔
- **THEN** 系统 MUST 生成一张全屏 JPEG 文件

#### Scenario: 间隔下限约束
- **WHEN** 用户尝试设置小于 60 秒的间隔
- **THEN** 系统 MUST 拒绝并提示最小间隔为 60 秒

### Requirement: 截屏索引
系统 SHALL 为每张截屏入库索引，包含时间、文件路径与尺寸。

#### Scenario: 索引可查
- **WHEN** 生成一张截屏
- **THEN** 系统 MUST 入库一条含时间/路径/尺寸的索引记录

### Requirement: 截屏浏览
系统 SHALL 在密码保护下以缩略图网格与单张查看展示截屏记录。

#### Scenario: 查看截屏
- **WHEN** 监护人通过密码校验打开截屏浏览器
- **THEN** 系统 MUST 展示截屏缩略图并支持单张放大查看

### Requirement: 截屏保留期清理
系统 SHALL 按可配置保留天数自动删除过期截屏文件及其索引。

#### Scenario: 过期截屏被删
- **WHEN** 某截屏超出保留天数
- **THEN** 系统 MUST 删除其文件与索引记录