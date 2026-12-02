## 用来学习 GitHub Actions


## 3. 什么是 GitHub Actions？

GitHub Actions 是 GitHub 提供的自动化工具，可以帮助开发人员实现 CI/CD。

通过编写 YAML 配置文件，定义什么时候执行任务，以及需要执行哪些操作。

常见概念：

| 概念 | 说明 |
|---|---|
| Workflow | 自动化工作流 |
| Event | 触发工作流的事件 |
| Job | 工作流中的任务 |
| Step | 任务中的执行步骤 |
| Action | 可复用的自动化操作 |
| Runner | 执行任务的机器 |

GitHub Actions 配置文件默认存放在：

```text
.github/
    workflows/
        ci.yml
```

## 4. 简单示例：Push 自动触发 CI

### 4.1 创建配置文件

在 GitHub 项目中创建：

```text
.github/workflows/ci.yml
```

### 4.2 编写配置

```yaml
name: Simple CI

# 当代码推送到 main 分支时触发
on:
  push:
    branches:
      - main

# 定义任务
jobs:
  test:
    runs-on: ubuntu-latest

    steps:
      # 获取项目代码
      - name: Checkout Code
        uses: actions/checkout@v4

      # 输出信息
      - name: Run Test
        run: echo "Hello GitHub CI/CD!"

      # 查看当前目录
      - name: Show Files
        run: ls -la
```

### 4.3 执行流程

1. 开发人员修改代码。
2. 使用 git push 将代码推送到 GitHub。
3. GitHub 检测到 main 分支有新的提交。
4. 自动触发 GitHub Actions。
5. GitHub 创建 Ubuntu Runner。
6. Runner 下载项目代码。
7. 执行配置文件中的命令。
8. 执行成功后，在 Actions 页面显示绿色对勾。

### 4.4 如何查看执行结果？

进入 GitHub 项目：

```text
GitHub Repository
        |
        v
      Actions
        |
        v
   Simple CI
        |
        v
    查看执行日志
```

如果执行成功，会显示绿色对勾；如果执行失败，会显示红色叉号，可以查看日志定位问题。

## 5. 总结

通过这个简单示例，我们初步了解了：

- CI/CD 的基本概念。
- GitHub Actions 的作用。
- Workflow 配置文件的结构。
- 如何通过 Git Push 触发自动化任务。
- 如何使用 Runner 执行自动化命令。
- 如何查看 GitHub Actions 的执行结果。

**核心思想：开发人员只需要提交代码，GitHub 就可以自动执行预先定义好的任务。**