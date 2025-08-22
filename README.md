# hi38x1-pac

HiSilicon Hi3861/Hi3881 Peripheral Access Crate


# 本提交版本的代码修改说明
1. cargo.toml 引用的代码版本更新到 
	bare-metal 更新到 "1.0.0" 版本
	vcell 更新到 "0.1.3"  版本
	riscv 更新到 "0.14.0" 版本
2. 	针对以上依赖库更新源代码做的兼容性修正如下：
	修改的文件：
	(1) 修改src/lib.rs 更改文件 645行代码riscv::interrupt::free(|_| {  为 riscv::interrupt::free(|| {  


## License

This project is licensed under either Mulan PSL v2 or MIT.

```text
Copyright (c) 2020 Zui Yu & Luo Jia
hi38x1-pac is licensed under Mulan PSL v2.
You can use this software according to the terms and conditions of the Mulan PSL v2.
You may obtain a copy of Mulan PSL v2 at:
         http://license.coscl.org.cn/MulanPSL2
THIS SOFTWARE IS PROVIDED ON AN "AS IS" BASIS, WITHOUT WARRANTIES OF ANY KIND,
EITHER EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO NON-INFRINGEMENT,
MERCHANTABILITY OR FIT FOR A PARTICULAR PURPOSE.
See the Mulan PSL v2 for more details.
```
