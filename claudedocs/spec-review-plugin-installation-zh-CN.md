# ClaudeMem-Rust 插件安装规范评审报告

**评审日期**: 2026-02-09
**规范文件**: spec-claudemem-plugin-installation.zh-CN.md
**评审人**: Spec Critic
**评分**: 92/100

## 评审结论: ✅ APPROVED (with notes)

## 1. 完整性检查

### ✅ 通过项 (9/11)

- [x] **AC1: 目录结构完整性** - 非常详细，包含所有必需文件和验证方法
- [x] **AC2: 二进制文件构建** - 清晰的构建步骤和验证命令
- [x] **AC3: MCP服务器配置** - 完整的.mcp.json示例和环境变量说明
- [x] **AC4: Hook脚本配置** - 详细的hooks.json配置和脚本要求
- [x] **AC5: Daemon集成** - 明确的启动方式和API端点
- [x] **AC6: 插件安装流程** - 两种安装方式（本地构建/预编译）
- [x] **AC7: 跨平台支持** - 5个平台的构建矩阵
- [x] **AC8: 故障排查** - 4个常见问题的诊断和解决
- [x] **边界条件** - 6个edge case (EC1-EC6) 覆盖全面
- [x] **非功能需求** - NFR1-4 (性能/安全/兼容性/可维护性)
- [x] **实施策略** - 3阶段(P0/P1/P2)划分合理

### ⚠️ 需要澄清项 (2/11)

#### Issue #1: AC3 - MCP stdio模式实现细节不完整

**问题描述**:
规范中提到"支持 `--mode stdio` 参数"，但未明确说明：
- stdio模式下的消息格式（JSON-RPC如何通过stdin/stdout传输）
- 是否需要daemon URL参数（stdio模式应该独立运行）
- 如何处理MCP服务器的生命周期（谁启动/停止）

**当前表述** (AC2, line 83-85):
```
- 支持 `--mode stdio` 参数（JSON-RPC via stdin/stdout）
- 支持 `--daemon-url http://localhost:37778` 参数（HTTP daemon 模式）
```

**问题**: 
- stdio模式应该**不需要**daemon-url参数
- 当前描述暗示stdio和daemon模式可以同时使用，这是矛盾的

**建议修改**:
```diff
- **claudemem-mcp**：
-   - 支持 `--mode stdio` 参数（JSON-RPC via stdin/stdout）
-   - 支持 `--daemon-url http://localhost:37778` 参数（HTTP daemon 模式）
+ **claudemem-mcp**：
+   - **stdio模式** (`--mode stdio`): 
+     - 直接通过stdin/stdout处理JSON-RPC
+     - 嵌入式存储，无需daemon
+     - 由Claude Code直接启动和管理
+   - **daemon模式** (`--daemon-url URL`):
+     - 作为HTTP客户端连接daemon
+     - 用于高级场景（多会话共享、后台任务）
```

#### Issue #2: AC6 - 安装流程路径不明确

**问题描述**:
安装方式一使用符号链接到marketplace，但规范未说明：
- `.claude-plugin`目录应该在项目根目录还是安装目录
- 用户如何将插件"放入"Claude Code的插件目录
- `/plugin install`命令的实际工作原理

**当前表述** (AC6, line 279-280):
```bash
mkdir -p ~/.claude-marketplaces
ln -s $(pwd) ~/.claude-marketplaces/claudemem-rust
```

**问题**:
- 如果`$(pwd)`是项目根目录，整个项目会被链接（包括src/, target/等）
- 用户可能不理解为什么需要这样做
- 缺少替代方案（如直接复制.claude-plugin目录）

**建议添加**:
```markdown
**说明**: 
- **方式A（开发模式）**: 使用符号链接，适合开发者
- **方式B（用户模式）**: 仅复制.claude-plugin目录到安装位置
```bash
  # 安装到用户插件目录
  cp -r .claude-plugin ~/.claude-plugins/claudemem-rust
```

## 2. 可测试性检查

### ✅ 所有AC都可测试

每个AC都有明确的"验证方法"，包括：
- Shell命令（test, file, chmod等）
- 预期输出
- 测试输入示例

### ✅ 输入/输出示例完整

提供了3个详细的示例：
- MCP握手（例1）
- Hook脚本输入（例2）
- 搜索工具调用（例3）

### ⚠️ 建议补充

**stdio消息格式示例**:
建议在AC3中添加stdio模式的消息流示例：

```json
// stdin (来自Claude Code)
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{...}}

// stdout (返回给Claude Code)
{"jsonrpc":"2.0","id":1,"result":{...}}

// stdin
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{...}}

// stdout
{"jsonrpc":"2.0","id":2,"result":{...}}
```

## 3. 边界条件检查

### ✅ 覆盖全面 (6/6)

- EC1: Daemon未运行 ✅
- EC2: 存储文件损坏 ✅
- EC3: 架构不匹配 ✅
- EC4: 端口冲突 ✅
- EC5: 权限不足 ✅
- EC6: MCP协议版本不匹配 ✅

### ⚠️ 建议补充

**EC7: 跨平台路径问题**:
- Windows使用反斜杠`\`，Unix使用正斜杠`/`
- 建议添加: "脚本应使用跨平台路径处理或明确指出支持的操作系统"

## 4. 错误处理检查

### ✅ 所有错误场景都有明确的处理方式

每个EC都包含：
- 场景描述
- 处理代码（bash/rust）
- 错误消息（用户友好的emoji提示）

### ✅ 错误消息质量高

格式一致：
```
❌ Error: 明确的问题
💡 建议: 可操作的解决步骤
```

## 5. 时间估算检查

### ⚠️ 估算偏乐观

**当前估算**: 5-8天
- P0: 2-3天
- P1: 1-2天
- P2: 2-3天

**实际可能需要**: 7-10天

**理由**:
1. P0: 添加stdio模式可能需要4-8小时（需要重构现有代码）
2. 跨平台构建：首次设置可能需要2-4小时（配置CI、测试不同平台）
3. 集成测试：修复问题可能需要2-4小时（不是2-4小时总共）

**建议**:
```diff
- **总计**: 5-8天
+ **总计**: 7-10天（乐观）- 14-20天（保守）
+ 
+ **风险缓冲**: +30%时间用于：
+   - 跨平台兼容性问题
+   - CI/CD配置调试
+   - 未知的技术债务
```

## 6. 文档质量检查

### ✅ 优点

- 中文语言质量: 95%
- 专业术语使用准确
- 代码示例格式清晰
- 表格易读（AC7的构建矩阵）

### ⚠️ 小问题

1. **术语不一致**:
   - line 9: "HTTP daemon"
   - line 224: "Daemon"（大写）
   - 建议: 统一为"daemon"或"Daemon"

2. **缺少术语表**:
   - 建议在概述后添加术语定义：
     - MCP (Model Context Protocol)
     - JSON-RPC
     - stdio (标准输入/输出)
     - daemon (后台进程)

## 7. 实施可行性检查

### ✅ Strategy 1 (Pure Rust Plugin) 合理

基于之前的架构分析：
- ✅ stdio模式是Claude Code推荐
- ✅ Rust性能优势明显
- ✅ 符合"Rust原生"目标

### ⚠️ 技术风险

**风险#1: stdio模式实现复杂度**
- 当前claudemem-mcp是HTTP服务器架构
- 改为stdio需要重构通信层
- **缓解**: P0阶段应该预留充足时间

**风险#2: Hooks脚本的jq依赖**
- 所有wrapper脚本依赖jq（JSON解析器）
- 用户系统可能未安装jq
- **建议**: 在AC1中添加jq到prerequisites检查

```bash
# 添加到AC1验证方法
command -v jq || { echo "❌ Error: jq required. Install: brew install jq"; exit 1; }
```

## 8. 最终评分

| 维度 | 得分 | 满分 | 说明 |
|------|------|------|------|
| 完整性 | 18 | 20 | 缺少stdio细节和安装路径说明 |
| 可测试性 | 20 | 20 | 所有AC都有验证方法 |
| 边界条件 | 18 | 20 | 覆盖全面，缺少跨平台路径 |
| 错误处理 | 20 | 20 | 6个EC都清晰 |
| 时间估算 | 8 | 10 | 偏乐观 |
| 文档质量 | 8 | 10 | 中文优秀，缺少术语表 |
| **总计** | **92** | **100** | **优秀，可批准实施** |

## 9. 批准条件

### ✅ 主要问题已解决

规范的8个AC都可测试，6个EC都有处理，可以开始实施。

### 建议在实施时注意

1. **stdio模式实现** (Issue #1):
   - 明确stdio vs daemon模式的区别
   - stdio模式应该是**独立**的，不需要daemon

2. **安装流程简化** (Issue #2):
   - 提供更清晰的安装路径说明
   - 区分开发模式和用户模式

3. **时间管理**:
   - 预留额外的30%缓冲时间
   - 优先完成P0任务再考虑P1/P2

4. **依赖检查**:
   - 添加jq到prerequisites
   - 在setup.sh中验证所有依赖

## 10. 给实施者的建议

1. **P0阶段优先级**:
   - ⭐⭐⭐ stdio模式实现（最重要）
   - ⭐⭐ 跨平台二进制构建
   - ⭐ 修复hook脚本路径

2. **测试策略**:
   - 先在单个平台验证stdio模式
   - 再扩展到其他平台
   - 使用现有的test-integration.sh作为基准

3. **风险监控**:
   - 如果stdio模式实现超过8小时，重新评估架构
   - 考虑回退到"混合模式"（strategy 2）

## 结论

**✅ APPROVED FOR IMPLEMENTATION**

这是一个高质量、详细的规范文档。虽然有两处需要澄清的地方（stdio模式和安装流程），但不妨碍开始实施。建议实施者在开始P0任务前先确认stdio模式的架构设计。

**下一步行动**:
1. 实施者确认stdio模式的技术方案
2. 创建P0阶段的详细任务清单
3. 开始stdio模式的代码实现

---

**评审人签名**: Spec Critic 🎓
**日期**: 2026-02-09
