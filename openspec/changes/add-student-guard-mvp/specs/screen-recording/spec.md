# Spec Delta

## Purpose

定义学生模式的定时截屏契约：按间隔抓取全屏存图、索引入库、密码保护浏览与保留期自动清理，为监护人提供屏幕留痕。

## ADDED Requirements

### Requirement: 定时截屏
启用截屏时，系统 SHALL 按可配置间隔抓取全屏并保存为 JPEG，间隔 MUST NOT 小于 10 秒。

#### Scenario: 按间隔生成截屏
- **WHEN** 截屏启用且达到设定间隔
- **THEN** 系统 MUST 生成一张全屏 JPEG 文件

#### Scenario: 间隔下限约束
- **WHEN** 用户尝试设置小于 10 秒的间隔
- **THEN** 系统 MUST 拒绝并提示最小间隔为 10 秒

### Requirement: 截屏索引
系统 SHALL 为每张截屏入库索引，包含时间、文件路径与尺寸。

#### Scenario: 索引可查
- **WHEN** 生成一张截屏
- **THEN** 系统 MUST 入库一条含时间/路径/尺寸的索引记录

### Requirement: 截屏浏览
系统 SHALL 在密码保护下以缩略图网格与单张查看展示截屏记录，图片 MUST 经授权的 asset 协议加载（scope 限定截屏目录），并支持幻灯片回放。

#### Scenario: 查看截屏
- **WHEN** 监护人通过密码校验打开截屏浏览器
- **THEN** 系统 MUST 展示截屏缩略图并支持单张放大查看

#### Scenario: 图片可加载
- **WHEN** 浏览器渲染截屏缩略图或单张大图
- **THEN** 系统 MUST 通过 asset 协议成功加载对应 JPEG（不得显示破损图）

#### Scenario: 幻灯片回放
- **WHEN** 监护人启动幻灯片回放
- **THEN** 系统 MUST 按固定间隔逐张切换展示截屏

### Requirement: 截屏清除确认
清除截屏 SHALL 先经原生确认对话框征得监护人同意，未确认 MUST NOT 删除任何文件或索引。

#### Scenario: 确认后清除
- **WHEN** 监护人点击清除并在确认对话框选择同意
- **THEN** 系统 MUST 删除全部截屏文件与索引

#### Scenario: 取消不清除
- **WHEN** 监护人点击清除但在确认对话框选择取消
- **THEN** 系统 MUST NOT 删除任何截屏文件或索引

### Requirement: 截屏保留期清理
系统 SHALL 按可配置保留天数自动删除过期截屏文件及其索引。

#### Scenario: 过期截屏被删
- **WHEN** 某截屏超出保留天数
- **THEN** 系统 MUST 删除其文件与索引记录