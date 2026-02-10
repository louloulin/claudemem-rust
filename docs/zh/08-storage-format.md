# 存储格式说明

**ClaudeMem Rust** - .cmem 文件格式完整参考

## 概述

ClaudeMem 使用专有的单文件存储格式 `.cmem`,灵感来源于 Memvid 和 SQLite。该格式将所有数据(observations、summaries、sessions、索引)存储在单个文件中,提供出色的性能、便携性和数据完整性。

**核心特性**:
- 🎯 **单文件设计** - 所有数据在一个文件中,易于管理和备份
- ⚡ **崩溃安全** - Write-Ahead Log (WAL) 确保数据完整性
- 🔍 **混合搜索** - Tantivy 全文搜索 + HNSW 向量搜索
- 🗜️ **高效压缩** - Zstandard 算法实现 3-5x 压缩比
- 🔐 **完整性校验** - BLAKE3 校验和防止数据损坏
- 📈 **版本控制** - Schema 演进和向后兼容支持

## .cmem 文件格式

### 文件结构布局

`.cmem` 文件采用分段的页式结构,所有部分通过文件头中的偏移量定位:

```
┌─────────────────────────────────────────────────────┐
│  File Header (4 KB 固定大小)                          │
│  • Magic Number: "CMEM"                              │
│  • Version: (major, minor, patch)                    │
│  • Checksum: BLAKE3 哈希                             │
│  • Section Offsets: WAL/Data/Indexes/TOC             │
│  • Timestamps: created_at, last_modified             │
├─────────────────────────────────────────────────────┤
│  Write-Ahead Log (1-64 MB 循环日志)                  │
│  • Transaction entries (JSON Lines 格式)             │
│  • Sequence numbers                                  │
│  • Entry types: Begin/Frame/Commit/Rollback          │
├─────────────────────────────────────────────────────┤
│  Data Segments (变长)                                 │
│  • Observations (Zstd 压缩)                           │
│  • Summaries (Zstd 压缩)                              │
│  • Sessions (未压缩)                                  │
│  • Metadata                                          │
├─────────────────────────────────────────────────────┤
│  Lexical Index (Tantivy 全文索引)                    │
│  • Inverted index (BM25)                             │
│  • Term dictionary                                   │
│  • Stored fields                                     │
├─────────────────────────────────────────────────────┤
│  Vector Index (HNSW 向量索引)                        │
│  • HNSW graph structure                              │
│  • Embedding vectors (1536-dim)                      │
│  • Cosine similarity metrics                         │
├─────────────────────────────────────────────────────┤
│  Time Index (B-tree 时间索引)                        │
│  • Timeline ordering                                 │
│  • Range queries                                     │
├─────────────────────────────────────────────────────┤
│  Table of Contents (TOC)                             │
│  • Segment offsets and sizes                         │
│  • Free space map                                    │
│  • Statistics                                        │
└─────────────────────────────────────────────────────┘
```

### 文件大小示例

典型 `.cmem` 文件的大小组成:

| 组件 | 大小 (10,000 observations) | 百分比 |
|------|---------------------------|--------|
| Header | 4 KB | <0.1% |
| WAL | 16 MB | 5% |
| Data Segments (compressed) | ~50 MB | 16% |
| Tantivy Index | ~20 MB | 6% |
| HNSW Index | ~200 MB | 62% |
| Time Index | ~5 MB | 2% |
| TOC | ~1 MB | <1% |
| **总计** | **~292 MB** | **100%** |

> **注意**: HNSW 向量索引占用大部分空间,因为它存储了每个 observation 的 1536 维嵌入向量。

## 文件头部 (Header)

### Header 结构

文件头是固定的 4 KB (4096 字节),包含所有元数据和段偏移量。

**位置**: 文件起始偏移 0
**大小**: 4096 字节
**序列化**: bincode
**校验和**: BLAKE3

### Rust 定义

```rust
pub struct FileHeader {
    /// Magic number: "CMEM" (4 bytes)
    pub magic: [u8; 4],
    /// Version (major, minor, patch)
    pub version: (u16, u16, u16),
    /// Header checksum (BLAKE3, 32 bytes)
    pub header_checksum: [u8; 32],
    /// Header size (should be 4096)
    pub header_size: u64,
    /// WAL offset
    pub wal_offset: u64,
    /// WAL size
    pub wal_size: u64,
    /// Data segments offset
    pub data_offset: u64,
    /// Data segments size
    pub data_size: u64,
    /// Lexical index offset (Tantivy)
    pub lex_offset: u64,
    /// Lexical index size
    pub lex_size: u64,
    /// Vector index offset (HNSW)
    pub vec_offset: u64,
    /// Vector index size
    pub vec_size: u64,
    /// Time index offset
    pub time_offset: u64,
    /// Time index size
    pub time_size: u64,
    /// Table of Contents offset
    pub toc_offset: u64,
    /// Table of Contents size
    pub toc_size: u64,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last modified timestamp
    pub last_modified: DateTime<Utc>,
}
```

### 字段说明

#### magic
- **值**: `b"CMEM"` (ASCII 字符)
- **用途**: 文件类型识别,防止打开错误的文件
- **验证**: 打开文件时必须匹配

#### version
- **格式**: `(major, minor, patch)` - 例如 `(0, 1, 0)`
- **当前版本**: `(0, 1, 0)`
- **兼容性规则**:
  - `major` 必须匹配 (0 vs 0 = 兼容, 0 vs 1 = 不兼容)
  - `minor` 向后兼容 (0.1 可以读取 0.0 的文件)
  - `patch` 不影响兼容性

#### header_checksum
- **算法**: BLAKE3
- **大小**: 32 字节
- **计算**: 对除 `header_checksum` 字段本身外的整个 header 进行哈希
- **验证**: 每次打开文件时验证,防止数据损坏

#### 段偏移和大小
每个段都有 `offset` 和 `size` 字段:
- `offset`: 段在文件中的起始字节位置
- `size`: 段的字节大小
- **用途**: 快速定位任意段,无需扫描整个文件

#### 时间戳
- `created_at`: 文件创建时间 (UTC)
- `last_modified`: 最后修改时间 (UTC)
- **用途**: 备份、同步、调试

### Header 创建和验证示例

```rust
use claudemem_store::FileHeader;

// 创建新 header
let header = FileHeader::new((0, 1, 0));

// 验证 header
match header.validate() {
    Ok(()) => println!("Header valid"),
    Err(e) => eprintln!("Header invalid: {}", e),
}

// 计算并更新校验和
header.update_checksum();

// 验证校验和
if header.verify_checksum() {
    println!("Checksum verified");
}

// 序列化为字节
let encoded = header.encode()?;

// 从字节反序列化
let decoded = FileHeader::decode(&encoded)?;
```

## 预写日志 (WAL)

### WAL 概述

Write-Ahead Log (WAL) 是一个事务日志,确保崩溃后的数据恢复能力。

**目的**:
- ✅ **原子性**: 事务要么完全成功,要么完全回滚
- ✅ **持久性**: 提交的数据不会因崩溃而丢失
- ✅ **崩溃恢复**: 系统重启后可以从 WAL 恢复未提交的数据

### WAL 格式

**位置**: `.cmem.wal` (独立于主文件的附属文件)
**格式**: JSON Lines (JSONL)
**编码**: UTF-8

每个 WAL 条目是一行 JSON:

```json
{"seq":0,"entry_type":"Begin","data":[]}
{"seq":1,"entry_type":{"Frame":{"id":"mem-1234567890-abcd"}},"data":[...]}
{"seq":2,"entry_type":"Commit","data":[]}
```

### WAL 条目类型

```rust
pub enum WalEntryType {
    /// 开始事务
    Begin,
    /// 写入数据帧
    Frame { id: String },
    /// 提交事务
    Commit,
    /// 回滚事务
    Rollback,
}
```

#### 事务流程

```
1. Begin
   ↓
2. Frame (数据帧,可以有多个)
   ↓
3. Commit (成功) 或 Rollback (失败)
```

### WAL 结构

```rust
pub struct WalEntry {
    /// 序列号 (单调递增)
    pub seq: u64,
    /// 条目类型
    pub entry_type: WalEntryType,
    /// 数据负载 (bincode 序列化的数据)
    pub data: Vec<u8>,
}
```

### WAL 工作流程

#### 写入流程

```rust
use claudemem_store::Wal;

// 打开 WAL
let mut wal = Wal::open("/path/to/store.cmem.wal")?;

// 开始事务
wal.append(WalEntryType::Begin, vec![])?;

// 写入数据帧
let data = bincode::serialize(&memory)?;
wal.append(WalEntryType::Frame { id: memory.id }, data)?;

// 提交事务
wal.append(WalEntryType::Commit, vec![])?;

// 刷新到磁盘
wal.sync()?;
```

#### 恢复流程

```rust
// 重放 WAL
let entries = wal.replay()?;

for entry in entries {
    match entry.entry_type {
        WalEntryType::Begin => {
            // 开始新事务
        }
        WalEntryType::Frame { id } => {
            // 解析数据并恢复
            let memory: Memory = bincode::deserialize(&entry.data)?;
            // 恢复到数据段
        }
        WalEntryType::Commit => {
            // 提交事务
        }
        WalEntryType::Rollback => {
            // 回滚事务
        }
    }
}

// 清空已恢复的 WAL
wal.truncate()?;
```

### WAL 配置

| 配置 | 默认值 | 说明 |
|------|--------|------|
| 文件位置 | `store.cmem.wal` | 与主文件同目录 |
| 最大大小 | 64 MB | 超过后触发 checkpoint |
| 循环缓冲 | 是 | 旧条目在 checkpoint 后删除 |
| 刷新策略 | 每次 append | `fsync` 确保持久化 |

### WAL 性能影响

- **写入延迟**: +1-2ms (由于 `fsync`)
- **崩溃恢复时间**: 取决于 WAL 大小
  - 1 MB WAL: ~100ms
  - 64 MB WAL: ~2-3 秒
- **空间开销**: 临时存储未 checkpoint 的数据

## 数据帧 (Data Frames)

### Frame 概述

数据帧是实际用户数据 (observations、summaries、sessions) 的存储单位。

**特点**:
- 使用 Zstandard (zstd) 压缩
- 支持快速随机访问 (通过 TOC)
- 压缩比通常为 3-5x

### Frame 结构

```rust
pub struct Frame {
    /// 压缩后的数据
    pub data: Vec<u8>,
    /// 原始大小
    pub original_size: usize,
    /// 压缩后大小
    pub compressed_size: usize,
}
```

### 压缩算法

**算法**: Zstandard (zstd)
**默认级别**: 3
**压缩比**:
- 文本数据: 3-5x
- JSON 数据: 4-6x
- 结构化数据: 2-3x

### 压缩示例

```rust
use claudemem_store::Frame;

// 原始数据
let data = b"This is a large text that will compress well. ".repeat(1000);

// 压缩 (level 3)
let frame = Frame::compress(&data, 3)?;

println!("Original: {} bytes", frame.original_size);
println!("Compressed: {} bytes", frame.compressed_size);
println!("Ratio: {:.2}%", frame.compression_ratio() * 100.0);

// 解压缩
let decompressed = frame.decompress()?;
assert_eq!(decompressed, data);
```

### 压缩性能

| 数据类型 | 原始大小 | 压缩后 | 压缩比 | 压缩时间 | 解压时间 |
|---------|---------|--------|--------|----------|----------|
| Observation (文本) | 1 KB | 250 B | 4.0x | 0.1 ms | 0.05 ms |
| Summary (AI 生成) | 5 KB | 1 KB | 5.0x | 0.3 ms | 0.1 ms |
| Session (元数据) | 200 B | 180 B | 1.1x | 0.01 ms | 0.01 ms |

> **注意**: 压缩级别 3 在压缩比和速度之间提供了最佳平衡。更高级别 (例如 10) 可以提高压缩比 10-20%,但压缩时间增加 3-5x。

## 索引结构

ClaudeMem 使用三种互补的索引实现快速混合搜索:

### 1. 词法索引 (Tantivy)

**用途**: 全文搜索 (关键词搜索)
**算法**: BM25 (Best Matching 25)
**语言**: 支持多语言分词 (中文、英文、日文等)

#### Tantivy 索引结构

```
Tantivy Index
├── Dictionary (词表)
│   ├── Term → postings list
│   └── Frequency statistics
├── Postings Lists (倒排列表)
│   ├── Doc IDs
│   └── Positions (可选)
├── Stored Fields (存储字段)
│   ├── id
│   ├── content
│   └── metadata
└── Norms (归一化因子)
    └── Document length normalization
```

#### 索引字段

| 字段 | 类型 | 索引 | 存储 | 用途 |
|------|------|------|------|------|
| id | String | ✅ | ✅ | 文档 ID |
| content | Text | ✅ | ✅ | 全文搜索 |
| memory_type | String | ✅ | ✅ | 类型过滤 |
| tags | Keyword | ✅ | ✅ | 标签搜索 |
| created | Integer | ✅ | ✅ | 时间排序 |

#### BM25 评分

```rust
score = IDF * (TF * (k1 + 1)) / (TF + k1 * (1 - b + b * doc_len / avg_doc_len))
```

**参数**:
- `k1 = 1.2`: 词频饱和参数
- `b = 0.75`: 长度归一化参数

### 2. 向量索引 (HNSW)

**用途**: 语义搜索 (向量相似度)
**算法**: HNSW (Hierarchical Navigable Small World)
**距离度量**: Cosine Similarity (余弦相似度)

#### HNSW 结构

```
HNSW Graph
├── Layer 2 (最稀疏,1-2个节点)
│   └── "高速公路" 连接
├── Layer 1 (中等密度)
│   └── 跨越不同区域的连接
└── Layer 0 (最密集,所有节点)
    └── 每个节点连接到最近的邻居
```

#### 嵌入向量

- **维度**: 1536 (OpenAI `text-embedding-ada-002`)
- **类型**: `f32` (32 位浮点数)
- **大小**: 1536 × 4 bytes = 6 KB per vector
- **归一化**: L2 归一化 (单位向量)

#### 余弦相似度

```rust
cosine_sim(a, b) = (a · b) / (||a|| * ||b||)
                 = a · b  (如果已归一化)
```

**分数范围**: -1 (相反) 到 1 (相同)
**搜索阈值**: 通常 >0.7 为相关

#### HNSW 参数

| 参数 | 默认值 | 说明 |
|------|--------|------|
| M | 16 | 每层节点的最大连接数 |
| ef_construction | 200 | 构建时的搜索宽度 |
| ef_search | 50 | 搜索时的候选数 |

### 3. 时间索引 (B-tree)

**用途**: 时间线查询、时间范围过滤
**结构**: B-tree
**键**: Unix timestamp (微秒)

#### 时间索引结构

```
B-tree
├── Internal Nodes (内部节点)
│   └── [timestamp_range] → child_pointer
└── Leaf Nodes (叶节点)
    └── timestamp → [doc_ids]
```

#### 时间查询示例

```rust
// 查询最近 1 小时的 observations
let start = Utc::now() - Duration::hours(1);
let end = Utc::now();

let results = store.query_timeline(start, end)?;
```

### 混合搜索 (RRF)

ClaudeMem 使用 **Reciprocal Rank Fusion (RRF)** 融合三种搜索结果:

```rust
fn reciprocal_rank_fusion(
    text_rank: usize,
    vector_rank: usize,
    time_rank: usize,
    k: f64,
) -> f64 {
    let mut score = 0.0;

    if text_rank > 0 {
        score += 1.0 / (k + text_rank as f64);
    }

    if vector_rank > 0 {
        score += 1.0 / (k + vector_rank as f64);
    }

    if time_rank > 0 {
        score += 1.0 / (k + time_rank as f64);
    }

    score
}
```

**参数**:
- `k = 60`: 平滑常数 (默认值)
- **未排名的结果**: 不贡献分数

#### RRF 示例

假设查询 "如何优化 Rust 代码性能":

| ID | 关键词排名 | 向量排名 | 时间排名 | RRF 分数 |
|----|-----------|---------|---------|----------|
| mem-1 | 1 | 3 | 5 | 0.0421 |
| mem-2 | 2 | 1 | 10 | 0.0417 |
| mem-3 | 5 | 2 | 1 | 0.0385 |
| mem-4 | 10 | 未排名 | 未排名 | 0.0139 |

计算 (mem-1):
```
score = 1/(60+1) + 1/(60+3) + 1/(60+5)
      = 0.01639 + 0.01587 + 0.00984
      = 0.0421
```

**最终排序**: mem-1 > mem-2 > mem-3 > mem-4

## 版本控制

### Schema 版本

**当前**: `(0, 1, 0)`

#### 版本号规则

- **Major (0)**: 不兼容的 API 变更
- **Minor (1)**: 向后兼容的功能添加
- **Patch (0)**: 向后兼容的 Bug 修复

#### 版本兼容性矩阵

| 文件版本 | 读取版本 | 兼容性 |
|---------|---------|--------|
| 0.1.0 | 0.1.0 | ✅ 完全兼容 |
| 0.1.0 | 0.2.0 | ✅ 向后兼容 (0.2 可以读取 0.1) |
| 0.1.0 | 1.0.0 | ❌ 不兼容 (major 不匹配) |

### Schema 演进

#### v0.1.0 → v0.2.0 (计划)

**新增功能**:
- 新字段: `Memory.embeddings` (预计算的嵌入向量)
- 新索引: 自适应 HNSW 参数
- 新压缩: Zdict 字典压缩

**迁移策略**:
```rust
// 自动迁移 (打开旧文件时)
if header.version == (0, 1, 0) {
    migrate_0_1_to_0_2(&mut store)?;
}
```

#### 数据迁移流程

```
1. 检测版本
   ↓
2. 备份原文件 (.cmem.bak)
   ↓
3. 读取旧格式数据
   ↓
4. 转换到新格式
   ↓
5. 重写文件
   ↓
6. 更新 header version
   ↓
7. 验证完整性
```

## 数据迁移

### 从 TypeScript SQLite 导入

ClaudeMem 提供完整的迁移工具,从 TypeScript 版本的 SQLite 数据库导入数据。

#### 迁移命令

```bash
claudemem import \
  --path ~/.claude-mem/database.db \
  --store migrated.cmem \
  --format sqlite
```

#### 迁移流程

```
1. 打开 SQLite 数据库
   ↓
2. 读取 schema 和数据
   ↓
3. 转换数据格式
   - observations → Memories
   - sessions → Sessions
   - summaries → Summaries
   ↓
4. 创建 .cmem 文件
   - 写入 header
   - 初始化 WAL
   - 写入数据段
   ↓
5. 构建索引
   - Tantivy 全文索引
   - HNSW 向量索引
   - B-tree 时间索引
   ↓
6. 验证数据完整性
   ↓
7. 完成
```

#### 数据映射

| TypeScript (SQLite) | Rust (.cmem) | 映射 |
|---------------------|--------------|------|
| `observations` 表 | `Memories` | 一对一 |
| `content` 字段 | `content` | 直接映射 |
| `timestamp` | `created` | ISO 8601 → DateTime |
| `embeddings` BLOB | `embedding` Vec\<f32\> | 反序列化 |
| `sessions` 表 | `Sessions` | 一对一 |
| `summaries` 表 | `Summaries` | 一对一 |

#### 迁移验证

```bash
# 验证迁移后的数据
claudemem query --store migrated.cmem --limit 10

# 检查文件完整性
claudemem check --store migrated.cmem

# 统计信息
claudemem stats --store migrated.cmem
```

### 导出为 JSON

```bash
claudemem export \
  --store ~/.claude-mem/store.cmem \
  --output backup.json \
  --format json
```

## 性能优化

### 压缩优化

#### 压缩级别对比

| 级别 | 压缩比 | 压缩速度 | 解压速度 | 推荐场景 |
|------|--------|----------|----------|----------|
| 1 (最快) | 2-3x | ⚡⚡⚡ | ⚡⚡⚡ | 实时写入 |
| 3 (默认) | 3-5x | ⚡⚡ | ⚡⚡⚡ | 平衡 |
| 10 (最佳) | 4-6x | ⚡ | ⚡⚡ | 归档存储 |

#### 压缩建议

- **实时写入**: 使用级别 3 (默认)
- **批量导入**: 使用级别 10 (更小文件)
- **冷存储**: 使用级别 10 + Zdict

### 索引优化

#### Tantivy 优化

| 配置 | 默认值 | 优化建议 |
|------|--------|----------|
| 分词器 | Smart | 中文使用 `ChineseTokenizer` |
| ngram | 无 | 添加 `bigram` 提高模糊匹配 |
| Doc Store | Compressed | 保持压缩 |

#### HNSW 优化

| 配置 | 默认值 | 优化建议 |
|------|--------|----------|
| M | 16 | 增加到 32 提高精度 (速度降低) |
| ef_construction | 200 | 增加到 400 提高索引质量 |
| ef_search | 50 | 根据查询调整: 快速=20, 精确=100 |

#### 索引大小控制

```rust
// 定期清理旧索引
let retention_days = 90;
store.cleanup_old_indices(retention_days)?;

// 压缩索引
store.compact_indices()?;
```

### WAL 优化

#### Checkpoint 策略

```rust
// 触发 checkpoint 的条件
if wal.size > 64 * 1024 * 1024  // 64 MB
    || wal.entry_count > 10000   // 10,000 条
    || time_since_last_checkpoint > Duration::hours(1)
{
    store.checkpoint()?;
}
```

#### WAL 性能调优

| 配置 | 快速写入 | 安全模式 |
|------|----------|----------|
| fsync 频率 | 每 100 条 | 每条 |
| 缓冲区大小 | 1 MB | 64 KB |
| 批量大小 | 1000 条 | 1 条 |

### 批量操作

```rust
// 批量写入 (比逐条写入快 10x)
let memories: Vec<Memory> = /* ... */;
store.store_batch(memories)?;

// 批量索引
let ids: Vec<String> = /* ... */;
store.index_batch(ids)?;
```

## 故障恢复

### 崩溃场景

#### 1. 写入过程中崩溃

**症状**: WAL 包含未提交的事务

**恢复流程**:
```rust
// 1. 打开文件时自动检测
let entries = wal.replay()?;

// 2. 分析 WAL 状态
if has_incomplete_transaction(&entries) {
    // 3. 回滚未提交的事务
    rollback_incomplete_transactions(&mut store)?;

    // 4. 重建受损索引
    store.rebuild_indices()?;
}
```

#### 2. 索引损坏

**症状**: 搜索返回空结果或崩溃

**恢复流程**:
```bash
# 检测索引损坏
claudemem check --store store.cmem

# 重建索引
claudemem rebuild-indexes --store store.cmem
```

#### 3. Header 损坏

**症状**: 无法打开文件 (Invalid magic number)

**恢复流程**:
```bash
# 尝试从备份恢复
claudemem restore --store store.cmem --backup store.cmem.bak

# 如果没有备份,手动修复 (高风险)
# 需要十六进制编辑器
```

### 数据完整性检查

```bash
# 完整性检查
claudemem check --store ~/.claude-mem/store.cmem

# 输出示例:
# ✓ Header checksum valid
# ✓ WAL consistent
# ✓ Data segments readable
# ✓ Tantivy index valid
# ✓ HNSW index valid
# ✗ Time index corrupted (重建建议)
```

### 备份和恢复

#### 备份策略

```bash
# 1. 完整备份 (包含 .cmem 和 .wal)
cp ~/.claude-mem/store.cmem ~/.claude-mem/backups/store-$(date +%Y%m%d).cmem
cp ~/.claude-mem/store.cmem.wal ~/.claude-mem/backups/store-$(date +%Y%m%d).wal

# 2. 压缩备份
gzip ~/.claude-mem/backups/store-$(date +%Y%m%d).cmem

# 3. 自动备份 (cron)
0 2 * * * /usr/local/bin/claudemem backup --store ~/.claude-mem/store.cmem
```

#### 恢复流程

```bash
# 1. 关闭所有访问
claudemem daemon-stop

# 2. 备份当前文件 (以防万一)
mv ~/.claude-mem/store.cmem ~/.claude-mem/store.cmem.failed

# 3. 恢复备份
cp ~/.claude-mem/backups/store-20260209.cmem ~/.claude-mem/store.cmem

# 4. 验证
claudemem check --store ~/.claude-mem/store.cmem

# 5. 重启
claudemem daemon-start
```

## 最佳实践

### 文件管理

#### 推荐文件大小

| 场景 | 推荐大小 | 原因 |
|------|----------|------|
| 个人使用 | <500 MB | 快速备份和迁移 |
| 团队共享 | 1-2 GB | 平衡性能和容量 |
| 企业级 | 分片存储 | 避免单点故障 |

#### 文件位置

| 平台 | 推荐路径 |
|------|----------|
| macOS | `~/Library/Application Support/ClaudeMem/store.cmem` |
| Linux | `~/.local/share/ClaudeMem/store.cmem` |
| Windows | `%APPDATA%\ClaudeMem\store.cmem` |

### 性能优化建议

#### 1. 批量写入

```rust
// ❌ 不好: 逐条写入
for memory in memories {
    store.store_memory(memory)?;
}

// ✅ 好: 批量写入
store.store_batch(memories)?;
```

#### 2. 异步索引

```rust
// 立即返回,后台索引
store.store_memory_async(memory)?;
```

#### 3. 定期维护

```bash
# 每周运行
claudemem compact --store ~/.claude-mem/store.cmem
claudemem vacuum --store ~/.claude-mem/store.cmem
```

### 备份策略

#### 自动备份

```bash
# macOS/Linux (cron)
0 2 * * * claudemem backup --store ~/.claude-mem/store.cmem --keep 7

# Windows (Task Scheduler)
# Schedule: Daily at 2:00 AM
# Command: claudemem backup --store %APPDATA%\ClaudeMem\store.cmem --keep 7
```

#### 远程备份

```bash
# rsync 到远程服务器
rsync -avz ~/.claude-mem/store.cmem user@backup-server:/backups/

# Rsync 到云存储
rclone copy ~/.claude-mem/store.cmem remote:claudemem-backups/
```

### 监控和告警

#### 健康检查

```bash
# 定期检查
claudemem health --store ~/.claude-mem/store.cmem
```

#### 监控指标

- 文件大小
- WAL 大小
- 索引大小
- 查询延迟
- 写入吞吐

#### 告警规则

```yaml
# Prometheus 告警规则
groups:
  - name: claudemem
    rules:
      - alert: StoreFileSize
        expr: claudemem_store_size_bytes > 2e9  # 2 GB
        annotations:
          summary: "Store file too large"
      - alert: WalSize
        expr: claudemem_wal_size_bytes > 50e6  # 50 MB
        annotations:
          summary: "WAL needs checkpoint"
```

## 故障排查

### 常见问题

#### 1. 文件损坏

**症状**: `Invalid magic number` 或 `Checksum verification failed`

**诊断**:
```bash
claudemem check --store store.cmem
```

**解决方案**:
```bash
# 从备份恢复
claudemem restore --store store.cmem --backup store.cmem.bak
```

#### 2. WAL 过大

**症状**: WAL 文件 >50 MB

**诊断**:
```bash
ls -lh ~/.claude-mem/store.cmem.wal
```

**解决方案**:
```bash
# 强制 checkpoint
claudemem checkpoint --store ~/.claude-mem/store.cmem
```

#### 3. 搜索慢

**症状**: 查询延迟 >1 秒

**诊断**:
```bash
claudemem stats --store ~/.claude-mem/store.cmem
```

**解决方案**:
```bash
# 重建索引
claudemem rebuild-indexes --store ~/.claude-mem/store.cmem

# 压缩数据
claudemem compact --store ~/.claude-mem/store.cmem
```

#### 4. 内存使用高

**症状**: 进程内存 >500 MB

**诊断**:
```bash
# 检查 HNSW 索引大小
du -sh ~/.claude-mem/hnsw/
```

**解决方案**:
```rust
// 调整 HNSW 参数
let hnsw_params = HNSWParams {
    m: 16,  // 降低到 8
    ef_construction: 200,
    ef_search: 50,
};
```

### 日志分析

```bash
# 启用调试日志
RUST_LOG=claudemem=debug claudemem serve --store store.cmem

# 分析日志
tail -f /var/log/claudemem/daemon.log | grep ERROR
```

### 性能分析

```bash
# CPU 分析
perf record -g claudemem serve --store store.cmem
perf report

# 内存分析
valgrind --tool=massif claudemem serve --store store.cmem
```

## 相关文档

- [安装指南](./01-installation.md) - 如何安装和配置 ClaudeMem
- [快速开始](./02-quickstart.md) - 5 分钟快速上手
- [架构说明](./03-architecture.md) - 深入了解系统架构
- [CLI 命令参考](./04-cli-reference.md) - 所有 CLI 命令详解
- [故障排查](./10-troubleshooting.md) - 完整的故障排查指南

## 技术支持

- **GitHub Issues**: https://github.com/yourusername/claudemem-rust/issues
- **文档**: https://docs.claudemem.com
- **社区**: https://discord.gg/claudemem

---

**存储格式版本**: 0.1.0
**最后更新**: 2026-02-09
