# Changelog


<sub>The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).</sub>



## [5.8.3] - 2026-12-18

### <!-- 1 -->🐛 Bug Fixes
- Bump go-runner to 1.5.0 (#659) by @adriencaccia in [#659](https://github.com/CodSpeedHQ/runner/pull/659)
- Use the vitest 5 bench fixture in setup-harness (#644) by @claude[bot] in [#644](https://github.com/CodSpeedHQ/runner/pull/644)


## [5.8.2] - 2026-12-17

### <!-- 0 -->🚀 Features
- Follow repository redirects when looking up the repository by @fargito in [#649](https://github.com/CodSpeedHQ/runner/pull/649)
- Add --walltime-sampling-rate option (#637) by @not-matthias in [#637](https://github.com/CodSpeedHQ/runner/pull/637)

### <!-- 1 -->🐛 Bug Fixes
- Keep the host's OTEL_* variables out of the benchmarks (#655) by @lvaroqui in [#655](https://github.com/CodSpeedHQ/runner/pull/655)

### <!-- 2 -->🏗️ Refactor
- Share one mock HTTP server across tests by @fargito

### <!-- 3 -->📚 Documentation
- Continue optimizing after setting up missing benchmarks (#651) by @SuperMuel in [#651](https://github.com/CodSpeedHQ/runner/pull/651)
- Add xMas Performance Challenge banner to the README (#646) by @art049 in [#646](https://github.com/CodSpeedHQ/runner/pull/646)


## [5.8.1] - 2026-12-01

### <!-- 1 -->🐛 Bug Fixes
- Retry the installer's archive download by @fargito in [#640](https://github.com/CodSpeedHQ/runner/pull/640)
- Retry the go-runner install by @fargito
- Retry pinned downloads on any error status by @fargito
- Remove runner FIFOs when the run ends by @not-matthias in [#636](https://github.com/CodSpeedHQ/runner/pull/636)

### <!-- 2 -->🏗️ Refactor
- Read callgraph failures from resultIssues by @fargito in [#638](https://github.com/CodSpeedHQ/runner/pull/638)

### <!-- 7 -->⚙️ Internals
- Bump the Rust toolchain from 1.88.0 to 1.100.0 (#632) by @adriencaccia in [#632](https://github.com/CodSpeedHQ/runner/pull/632)


## [5.8.0] - 2026-11-21

### <!-- 0 -->🚀 Features
- Report the macro runner configuration in the upload metadata (#631) by @GuillaumeLagrange in [#631](https://github.com/CodSpeedHQ/runner/pull/631)

### <!-- 1 -->🐛 Bug Fixes
- Make the unsupported system error actionable (#628) by @claude[bot] in [#628](https://github.com/CodSpeedHQ/runner/pull/628)


## [5.7.0] - 2026-11-14

### <!-- 0 -->🚀 Features
- Add --experimental-rep-bulk-cost flag (#620) by @not-matthias in [#620](https://github.com/CodSpeedHQ/runner/pull/620)
- Add codspeed-write-benchmarks skill by @not-matthias
- Collect the OTLP data exported by the benchmarks (#589) by @lvaroqui in [#589](https://github.com/CodSpeedHQ/runner/pull/589)
- Declare benchmarks run in another process by @lvaroqui in [#531](https://github.com/CodSpeedHQ/runner/pull/531)
- Bundle memtrack into the runner binary by @GuillaumeLagrange
- Bundle exec-harness into the runner binary by @GuillaumeLagrange
- Track subprocesses instead of preloading a library by @GuillaumeLagrange
- Add --walltime-unwinding-mode with DWARF stack size by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Quote each argument of a multi-argument command (#622) by @not-matthias in [#622](https://github.com/CodSpeedHQ/runner/pull/622)
- Compile node analysis workloads eagerly with sparkplug (#595) by @not-matthias in [#595](https://github.com/CodSpeedHQ/runner/pull/595)
- Infer Go and Java unwinding for both profilers by @not-matthias in [#603](https://github.com/CodSpeedHQ/runner/pull/603)
- Bump merged sampler and align unwinding arguments by @not-matthias in [#586](https://github.com/CodSpeedHQ/runner/pull/586)
- Pass stack sample size as --unwinding-stack-size by @not-matthias
- Install libc6-dbg during memory and walltime setup (#601) by @not-matthias in [#601](https://github.com/CodSpeedHQ/runner/pull/601)

### <!-- 10 -->💼 Other
- Inline aarch64 atomics in musl C code instead of linking libgcc by @adriencaccia
- Support building against musl by @GuillaumeLagrange
- Bump rustls-webpki and webpki root certs (#607) by @GuillaumeLagrange in [#607](https://github.com/CodSpeedHQ/runner/pull/607)
- Bump j178/prek-action from 2.0.4 to 3.0.0 (#495) by @dependabot[bot] in [#495](https://github.com/CodSpeedHQ/runner/pull/495)

### <!-- 2 -->🏗️ Refactor
- Move the CLI into the library by @GuillaumeLagrange
- Scope the rolling buffer display to the run environment (#506) by @GuillaumeLagrange in [#506](https://github.com/CodSpeedHQ/runner/pull/506)

### <!-- 3 -->📚 Documentation
- Mention benchmark writing in the plugin description by @not-matthias in [#621](https://github.com/CodSpeedHQ/runner/pull/621)
- Point optimize at codspeed-write-benchmarks by @not-matthias
- Point setup-harness at codspeed-write-benchmarks by @not-matthias

### <!-- 4 -->⚡ Performance
- Read the memtrack event stream through a 1 MiB buffer (#616) by @not-matthias in [#616](https://github.com/CodSpeedHQ/runner/pull/616)

### <!-- 6 -->🧪 Testing
- Run the executor tests in release by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Bump pinned valgrind-codspeed to 3.26.0-0codspeed14 (#626) by @adriencaccia in [#626](https://github.com/CodSpeedHQ/runner/pull/626)
- Release the runner with dist's defaults (#625) by @adriencaccia in [#625](https://github.com/CodSpeedHQ/runner/pull/625)
- Bump cargo-dist to 0.34.0 by @GuillaumeLagrange in [#623](https://github.com/CodSpeedHQ/runner/pull/623)
- Build the macOS release on macos-latest by @adriencaccia
- Run the release build on pull requests by @adriencaccia
- Bump pinned valgrind-codspeed to 3.26.0-0codspeed13 (#618) by @adriencaccia in [#618](https://github.com/CodSpeedHQ/runner/pull/618)
- Prime one shared rust-cache for the ubuntu-26.04 x64 jobs by @GuillaumeLagrange in [#608](https://github.com/CodSpeedHQ/runner/pull/608)
- Share one rust-cache entry per os across bpf-tests shards by @GuillaumeLagrange


## [5.6.3] - 2026-11-03

### <!-- 0 -->🚀 Features
- Always enable deterministic RNG (#600) by @not-matthias in [#600](https://github.com/CodSpeedHQ/runner/pull/600)

### <!-- 1 -->🐛 Bug Fixes
- Quiet expected libbpf warnings in a user namespace (#602) by @GuillaumeLagrange in [#602](https://github.com/CodSpeedHQ/runner/pull/602)
- Bump go-runner to 1.4.0 (#605) by @adriencaccia in [#605](https://github.com/CodSpeedHQ/runner/pull/605)


## [5.6.2] - 2026-11-03

### <!-- 0 -->🚀 Features
- Seed Go's global math/rand deterministically (#596) by @not-matthias in [#596](https://github.com/CodSpeedHQ/runner/pull/596)

### <!-- 7 -->⚙️ Internals
- Bump pinned valgrind-codspeed to 3.26.0-0codspeed12 (#604) by @adriencaccia in [#604](https://github.com/CodSpeedHQ/runner/pull/604)


## [5.6.1] - 2026-10-30

### <!-- 1 -->🐛 Bug Fixes
- Stop the libpython symlink warning from firing falsely by @not-matthias in [#594](https://github.com/CodSpeedHQ/runner/pull/594)

### <!-- 10 -->💼 Other
- Bump submodule to not loop on corrupted jit dump by @GuillaumeLagrange in [#599](https://github.com/CodSpeedHQ/runner/pull/599)

### <!-- 7 -->⚙️ Internals
- Bump CodSpeedHQ/action to v5.6.0 (#597) by @not-matthias in [#597](https://github.com/CodSpeedHQ/runner/pull/597)


## [5.6.0] - 2026-10-22

### <!-- 1 -->🐛 Bug Fixes
- Keep the user's HOME when wrapping commands with sudo (#588) by @lvaroqui in [#588](https://github.com/CodSpeedHQ/runner/pull/588)

### <!-- 2 -->🏗️ Refactor
- Spawn child processes with tokio::process (#587) by @lvaroqui in [#587](https://github.com/CodSpeedHQ/runner/pull/587)

### <!-- 7 -->⚙️ Internals
- Bump pinned valgrind-codspeed to 3.26.0-0codspeed10 (#593) by @adriencaccia in [#593](https://github.com/CodSpeedHQ/runner/pull/593)


## [5.5.0] - 2026-10-14

### <!-- 0 -->🚀 Features
- Split profile archive uploads into concurrent parts (#565) by @lvaroqui in [#565](https://github.com/CodSpeedHQ/runner/pull/565)

### <!-- 1 -->🐛 Bug Fixes
- Only set PYTHONPERFSUPPORT for exec-harness benchmarks (#584) by @not-matthias in [#584](https://github.com/CodSpeedHQ/runner/pull/584)

### <!-- 2 -->🏗️ Refactor
- Move the module event filter next to the decoder by @not-matthias

### <!-- 4 -->⚡ Performance
- Use mimalloc as the runner's global allocator by @not-matthias
- Stream each memtrack frame when finding module events by @not-matthias in [#578](https://github.com/CodSpeedHQ/runner/pull/578)
- Decode memtrack frames for module events in parallel by @not-matthias

### <!-- 6 -->🧪 Testing
- Run the memtrack benches on mimalloc by @not-matthias in [#581](https://github.com/CodSpeedHQ/runner/pull/581)
- Search artifacts of up to 100M events in the module event bench by @not-matthias
- Keep instrumented module event benches to 1M events by @not-matthias in [#576](https://github.com/CodSpeedHQ/runner/pull/576)
- Benchmark finding module events in a memtrack artifact by @not-matthias

### <!-- 7 -->⚙️ Internals
- Support Ubuntu 26.04 (#574) by @lvaroqui in [#574](https://github.com/CodSpeedHQ/runner/pull/574)
- Publish executable hashes and refresh the eBPF allowlist on release (#585) by @GuillaumeLagrange in [#585](https://github.com/CodSpeedHQ/runner/pull/585)
- Migrate to github default arm runners (#583) by @lvaroqui in [#583](https://github.com/CodSpeedHQ/runner/pull/583)


## [5.4.2] - 2026-10-09

### <!-- 1 -->🐛 Bug Fixes
- Always set PYTHONPERFSUPPORT (#577) by @not-matthias in [#577](https://github.com/CodSpeedHQ/runner/pull/577)

### <!-- 7 -->⚙️ Internals
- Pin exec-harness 1.4.1 (#580) by @adriencaccia in [#580](https://github.com/CodSpeedHQ/runner/pull/580)


## [5.4.1] - 2026-10-09

### <!-- 0 -->🚀 Features
- Apply the shared runtime env and node wrapper by @not-matthias
- Share the benchmark runtime env and add a node wrapper by @not-matthias
- Emit Python and Node perf maps in memory mode by @not-matthias
- Harvest perf maps and JIT unwind data for memtrack by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Emit the Node perf map in memory mode by @not-matthias in [#556](https://github.com/CodSpeedHQ/runner/pull/556)
- Only pass --interpreted-frames-native-stack in analysis mode by @not-matthias
- Keep every placement of a module mapped more than once by @not-matthias
- Label dropped benchmarks in the comparison table (#570) by @adriencaccia in [#570](https://github.com/CodSpeedHQ/runner/pull/570)
- Compare mapped module identity against a mapping, not stat by @not-matthias in [#563](https://github.com/CodSpeedHQ/runner/pull/563)
- Restore uretprobe-hijacked return addresses in captured stacks by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Split stack copy and hash into helpers by @not-matthias in [#564](https://github.com/CodSpeedHQ/runner/pull/564)

### <!-- 6 -->🧪 Testing
- Cover Python and Node allocations with JIT symbols by @not-matthias
- Run the executor tests against an unreleased valgrind (#571) by @lvaroqui in [#571](https://github.com/CodSpeedHQ/runner/pull/571)
- Reproduce uretprobe trampoline in nested allocator stacks by @not-matthias
- Run executor tests end-to-end in docker by @GuillaumeLagrange in [#566](https://github.com/CodSpeedHQ/runner/pull/566)

### <!-- 7 -->⚙️ Internals
- Pin memtrack 1.6.1 and exec-harness 1.4.0 (#575) by @adriencaccia in [#575](https://github.com/CodSpeedHQ/runner/pull/575)
- Add a concurrency group to the CI workflow (#573) by @lvaroqui in [#573](https://github.com/CodSpeedHQ/runner/pull/573)


## [5.4.0] - 2026-10-02

### <!-- 0 -->🚀 Features
- Expose the run id as a GitHub Actions step output (#551) by @moha-bekh in [#551](https://github.com/CodSpeedHQ/runner/pull/551)
- Enable rss tracking and memory flamegraphs by default by @not-matthias
- Log process stops and count them per reason by @not-matthias in [#543](https://github.com/CodSpeedHQ/runner/pull/543)
- Pause producers under ring pressure by @not-matthias
- Add experimental flag to capture allocation stacks by @not-matthias in [#522](https://github.com/CodSpeedHQ/runner/pull/522)
- Write memtrack module artifacts and metadata by @not-matthias
- Record mapped modules for offline stack attribution by @not-matthias
- Add MemtrackMetadata sharing ModuleArtifacts with walltime by @not-matthias
- Enable stack capture through the tracker by @not-matthias
- Add userspace stack-capture module by @not-matthias
- Capture allocation stacks in eBPF by @not-matthias
- Add agent-plugins manifest and MCP config by @art049
- Add Python allocator opt-out by @not-matthias in [#539](https://github.com/CodSpeedHQ/runner/pull/539)

### <!-- 1 -->🐛 Bug Fixes
- Error out when profile archive exceeds upload size limit (#557) by @lvaroqui in [#557](https://github.com/CodSpeedHQ/runner/pull/557)
- Honor falsey values of the deprecated memory flags by @not-matthias in [#553](https://github.com/CodSpeedHQ/runner/pull/553)
- Never resume a reused pid by @not-matthias
- Keep stack hashing scratch inside the ring record by @not-matthias
- Count stack-ring overflow as dropped events by @not-matthias
- Detach BPF links through forked fd holders by @not-matthias
- Read tracking_enabled from a global instead of an array map by @not-matthias
- Skip allocator symbols aliased at an attached offset by @not-matthias
- Honor deprecated experimental flags instead of ignoring them by @not-matthias in [#532](https://github.com/CodSpeedHQ/runner/pull/532)
- Detect free-threaded Python from venv and uv before setting PYTHONMALLOC by @not-matthias
- Support distributions CodSpeed publishes no valgrind package for (Arch, rolling releases) (#525) by @moha-bekh in [#525](https://github.com/CodSpeedHQ/runner/pull/525)

### <!-- 2 -->🏗️ Refactor
- Drop stack_hash from Free events by @not-matthias in [#558](https://github.com/CodSpeedHQ/runner/pull/558)
- Inline pid-key deserializer into metadata by @not-matthias
- Capture module mappings with perf by @not-matthias
- Move ELF artifact pipeline to executor/shared by @not-matthias
- Share the yes/no confirmation between the setup steps (#542) by @moha-bekh in [#542](https://github.com/CodSpeedHQ/runner/pull/542)

### <!-- 3 -->📚 Documentation
- Describe the mapping recorder by @not-matthias
- Link the readme logo to codspeed.io by @adriencaccia

### <!-- 4 -->⚡ Performance
- Buffer the decompressed memtrack event stream by @not-matthias in [#560](https://github.com/CodSpeedHQ/runner/pull/560)
- Warm up tar for several complete rounds by @not-matthias in [#555](https://github.com/CodSpeedHQ/runner/pull/555)
- Drop the teardown-dominated ls benchmark by @not-matthias
- Stop capturing stacks on free by @not-matthias
- Serialize memtrack frames into a buffer and compress in one shot by @codspeedbot
- Stream memtrack encoder frames instead of windows by @not-matthias
- Poll ring buffers every 1ms by @not-matthias
- Resolve stack fp chains off the ring poll thread by @not-matthias
- Switch to mimalloc to reduce memory usage and fragmentation by @not-matthias
- Pre-size the frame output buffer by @not-matthias
- Batch ring-buffer events over the channel by @not-matthias

### <!-- 6 -->🧪 Testing
- Ignore duplicate frees in cross-variant comparison by @not-matthias
- Measure ring-pressure pause under an allocation storm by @not-matthias
- Assert nested stack identities by @not-matthias
- Add nested allocation fixtures by @not-matthias
- Cover allocation stack capture by @not-matthias

### <!-- 7 -->⚙️ Internals
- Pin memtrack 1.6.0 (#561) by @adriencaccia in [#561](https://github.com/CodSpeedHQ/runner/pull/561)
- Run the clang-format hook serially by @codspeedbot in [#548](https://github.com/CodSpeedHQ/runner/pull/548)
- Benchmark runner-shared in memory mode by @not-matthias
- Bump samply-codspeed by @not-matthias in [#550](https://github.com/CodSpeedHQ/runner/pull/550)
- Cache runner builds across memtrack benchmark shards by @not-matthias in [#537](https://github.com/CodSpeedHQ/runner/pull/537)
- Add memtrack walltime benchmarks to CI by @not-matthias


## [5.3.1] - 2026-09-16

### <!-- 1 -->🐛 Bug Fixes
- Keep mmap/munmap/brk as deprecated artifact variants (#538) by @GuillaumeLagrange in [#538](https://github.com/CodSpeedHQ/runner/pull/538)
- Attach lifecycle and syscall hooks without perf_event_open by @GuillaumeLagrange

### <!-- 2 -->🏗️ Refactor
- Drop the unused mmap/munmap/brk events by @GuillaumeLagrange

### <!-- 6 -->🧪 Testing
- Allow a 1ms shortfall on the sleep round timing by @GuillaumeLagrange in [#536](https://github.com/CodSpeedHQ/runner/pull/536)

### <!-- 7 -->⚙️ Internals
- Pin memtrack 1.5.1 (#541) by @adriencaccia in [#541](https://github.com/CodSpeedHQ/runner/pull/541)
- Fix the clang-format hook failing to install (#540) by @adriencaccia in [#540](https://github.com/CodSpeedHQ/runner/pull/540)


## [5.3.0] - 2026-09-07

### <!-- 0 -->🚀 Features
- Add --memory-track-physical experimental flag by @not-matthias
- Fail early when the kernel has no BTF by @not-matthias in [#524](https://github.com/CodSpeedHQ/runner/pull/524)
- Add --track-allocators toggle for memory mode by @not-matthias in [#469](https://github.com/CodSpeedHQ/runner/pull/469)
- Log which authentication method the run uses by @fargito in [#521](https://github.com/CodSpeedHQ/runner/pull/521)
- Apply kernel memory tunables before memory-mode runs by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Silence dead-code lint on non-Linux for memory_track_physical by @not-matthias in [#529](https://github.com/CodSpeedHQ/runner/pull/529)
- Restore profiling sysctls by @not-matthias in [#507](https://github.com/CodSpeedHQ/runner/pull/507)

### <!-- 2 -->🏗️ Refactor
- Take TrackerOptions in the loading entry points by @not-matthias in [#526](https://github.com/CodSpeedHQ/runner/pull/526)
- Rename track-rmap toggle to track-physical by @not-matthias
- Extract kernel_release helper by @not-matthias
- Move linux_sysctl into executor helpers by @not-matthias

### <!-- 7 -->⚙️ Internals
- Pin memtrack 1.5.0 (#530) by @adriencaccia in [#530](https://github.com/CodSpeedHQ/runner/pull/530)


## [5.2.1] - 2026-08-24

### <!-- 0 -->🚀 Features
- Bump go-runner to 1.3.0 (#516) by @adriencaccia in [#516](https://github.com/CodSpeedHQ/runner/pull/516)


## [5.2.0] - 2026-08-24

### <!-- 0 -->🚀 Features
- Collect RSS via rss_stat and folio-rmap reconstruction (#453) by @not-matthias in [#453](https://github.com/CodSpeedHQ/runner/pull/453)
- Add opt-in per-thread dumps and subprocess measurement

### <!-- 1 -->🐛 Bug Fixes
- Detect cached libc debug symbols by file, not dpkg state (#509) by @GuillaumeLagrange in [#509](https://github.com/CodSpeedHQ/runner/pull/509)

### <!-- 7 -->⚙️ Internals
- Bump pinned valgrind-codspeed to 3.26.0-0codspeed7 (#515) by @adriencaccia in [#515](https://github.com/CodSpeedHQ/runner/pull/515)
- Small fixes for simulation subprocess tracking (#513) by @not-matthias in [#513](https://github.com/CodSpeedHQ/runner/pull/513)
- Stop skipping rustup wrapper for valgrind by @GuillaumeLagrange in [#493](https://github.com/CodSpeedHQ/runner/pull/493)


## [5.1.0] - 2026-08-18

### <!-- 0 -->🚀 Features
- Support CircleCI for GitHub repositories by @fargito

### <!-- 1 -->🐛 Bug Fixes
- Only use the rolling buffer for the local provider by @fargito

### <!-- 2 -->🏗️ Refactor
- Drop ghData and glData from the run environment metadata by @fargito in [#482](https://github.com/CodSpeedHQ/runner/pull/482)

### <!-- 3 -->📚 Documentation
- Bump action version to v5 (#488) by @adriencaccia in [#488](https://github.com/CodSpeedHQ/runner/pull/488)


## [5.0.2] - 2026-08-06

### <!-- 1 -->🐛 Bug Fixes
- Retry complete pinned binary downloads (#499) by @art049 in [#499](https://github.com/CodSpeedHQ/runner/pull/499)
- Accept --exclude-allocations and --cycle-estimation without a value by @not-matthias

### <!-- 3 -->📚 Documentation
- Drop stale "defaults to true" wording for allocation exclusion by @not-matthias

### <!-- 6 -->🧪 Testing
- Align exclude_allocations fixtures with the real default by @not-matthias in [#490](https://github.com/CodSpeedHQ/runner/pull/490)


## [5.0.1] - 2026-07-29

### <!-- 1 -->🐛 Bug Fixes
- Disable allocator exclusion by default (#489) by @not-matthias in [#489](https://github.com/CodSpeedHQ/runner/pull/489)


## [5.0.0] - 2026-07-28

### <!-- 0 -->🚀 Features
- Load eBPF through a delegated BPF token by @GuillaumeLagrange
- Enable cycle estimation and allocation exclusion by default by @not-matthias in [#461](https://github.com/CodSpeedHQ/runner/pull/461)
- Make samply profiler default for all OSes (#472) by @GuillaumeLagrange in [#475](https://github.com/CodSpeedHQ/runner/pull/475)

### <!-- 1 -->🐛 Bug Fixes
- Classify mapped libraries without init-userns privilege by @GuillaumeLagrange

### <!-- 10 -->💼 Other
- Bump the memtrack pin to 1.4.0 by @adriencaccia in [#484](https://github.com/CodSpeedHQ/runner/pull/484)

### <!-- 2 -->🏗️ Refactor
- Hook-based CPU isolation for the walltime runner by @GuillaumeLagrange

### <!-- 6 -->🧪 Testing
- Run every tracking test under both BPF variants by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Bump submodule to reduce debug info server timeouts by @GuillaumeLagrange
- Make tests run release builds of the binaries by @GuillaumeLagrange in [#456](https://github.com/CodSpeedHQ/runner/pull/456)
- Update submodule to fix fmt and ignore ubuntu debuginfod serv by @GuillaumeLagrange


## [4.19.1] - 2026-07-27

### <!-- 1 -->🐛 Bug Fixes
- Track successful posix_memalign allocations (#470) by @not-matthias in [#470](https://github.com/CodSpeedHQ/runner/pull/470)
- Prompt sudo on interactive stdin (#459) by @not-matthias in [#459](https://github.com/CodSpeedHQ/runner/pull/459)
- Reject empty command before executor setup (#467) by @not-matthias in [#467](https://github.com/CodSpeedHQ/runner/pull/467)

### <!-- 10 -->💼 Other
- Bump the memtrack pin to 1.3.0 by @adriencaccia in [#474](https://github.com/CodSpeedHQ/runner/pull/474)


## [4.19.0] - 2026-07-27

### <!-- 0 -->🚀 Features
- Remove eager allocator discovery by @not-matthias
- Attach allocator probes on demand via exec-mapping watcher by @not-matthias
- Add exec-mapping watcher BPF prog and inode maps by @not-matthias
- Add experimental --exclude-allocations setting by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Join attach worker thread on drop, not only on finish() by @not-matthias in [#445](https://github.com/CodSpeedHQ/runner/pull/445)
- Fail loud when a watcher mapping is unresolved on a live process by @not-matthias
- Canonicalize map_files dirent name for low-address mappings by @not-matthias
- Classify unprefixed jemalloc builds as jemalloc by @not-matthias
- Fail closed when tracking_enabled lookup fails by @not-matthias
- Lower zstd compression level to -5 to reduce serialization overhead by @not-matthias
- Wire MemtrackWriter serializer through BufWriter to fix per-event zstd compression bottleneck by @not-matthias

### <!-- 10 -->💼 Other
- Let the tracker own the poller and drain on shutdown by @not-matthias
- Return the underlying sink from MemtrackWriter::finish by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Split monolithic eBPF C and Rust into domain files by @not-matthias
- Split memtrack into module by @not-matthias
- Attach uprobes at resolved file offsets instead of func_name by @not-matthias
- Align cycle-estimation flag with experimental naming scheme by @not-matthias in [#425](https://github.com/CodSpeedHQ/runner/pull/425)

### <!-- 3 -->📚 Documentation
- Add crate AGENTS.md guide by @not-matthias in [#455](https://github.com/CodSpeedHQ/runner/pull/455)
- Stop hardcoding MCP tool schemas in the optimize skill by @fargito in [#451](https://github.com/CodSpeedHQ/runner/pull/451)

### <!-- 4 -->⚡ Performance
- Drain ringbuf bursts eagerly and reserve poller cores by @not-matthias in [#436](https://github.com/CodSpeedHQ/runner/pull/436)
- Grow the event ring buffer to 256 MiB by @not-matthias
- Wake the ringbuf consumer only past a data watermark by @not-matthias
- Pre-size and reuse the memtrack encode window buffer by @not-matthias
- Replace drain/writer threads with the encode pipeline by @not-matthias
- Add parallel zstd encode pipeline for artifact events by @not-matthias
- Detach BPF links in parallel at teardown by @not-matthias in [#440](https://github.com/CodSpeedHQ/runner/pull/440)
- Resolve allocator symbol offsets in parallel by @not-matthias

### <!-- 6 -->🧪 Testing
- Add dlopen/on-demand allocator tests + CI matrix by @not-matthias
- Benchmark encode_events with a realistic allocation trace by @not-matthias

### <!-- 7 -->⚙️ Internals
- Lower on-demand attach log to debug by @not-matthias in [#462](https://github.com/CodSpeedHQ/runner/pull/462)
- Install rust toolchain by explicit channel for older rustup by @not-matthias
- Also run runner-shared benchmarks in walltime mode by @not-matthias
- Dedup memtrack build deps into install-bpf-deps action by @not-matthias


## [4.18.4] - 2026-07-09

### <!-- 10 -->💼 Other
- Bump pinned valgrind-codspeed to 3.26.0-0codspeed6 (#448) by @adriencaccia in [#448](https://github.com/CodSpeedHQ/runner/pull/448)


## [4.18.3] - 2026-07-08

### <!-- 0 -->🚀 Features
- Bump valgrind-codspeed to 3.26.0-0codspeed5 (#444) by @adriencaccia in [#444](https://github.com/CodSpeedHQ/runner/pull/444)


## [4.18.2] - 2026-07-07

### <!-- 1 -->🐛 Bug Fixes
- Source forwarded env below memtrack's capability boundary by @not-matthias in [#439](https://github.com/CodSpeedHQ/runner/pull/439)


## [4.18.1] - 2026-06-24

### <!-- 0 -->🚀 Features
- Bump go-runner to 1.2.1 by @adriencaccia

### <!-- 3 -->📚 Documentation
- Document go-runner hash table and test-driven hash workflow by @adriencaccia in [#421](https://github.com/CodSpeedHQ/runner/pull/421)


## [4.18.0] - 2026-06-23

### <!-- 0 -->🚀 Features
- Bump valgrind-codspeed to 3.26.0-0codspeed4 by @adriencaccia
- Bump samply by @GuillaumeLagrange in [#415](https://github.com/CodSpeedHQ/runner/pull/415)
- Set env var to have node dump inlining information by @GuillaumeLagrange
- Change isolation logic to include samply and non root fallback by @GuillaumeLagrange
- Add experimental --cycle-estimation flag by @not-matthias in [#412](https://github.com/CodSpeedHQ/runner/pull/412)
- Make samply-codspeed a submodule rather than git rev with cargo by @GuillaumeLagrange in [#416](https://github.com/CodSpeedHQ/runner/pull/416)

### <!-- 1 -->🐛 Bug Fixes
- Honor locally-installed valgrind on non-apt systems by @not-matthias in [#414](https://github.com/CodSpeedHQ/runner/pull/414)


## [4.17.6] - 2026-06-18

### <!-- 0 -->🚀 Features
- Show memtrack capability status in setup status by @not-matthias
- Run memtrack sudo-less via file capabilities by @not-matthias
- Use extra events when using samply on linux by @GuillaumeLagrange in [#404](https://github.com/CodSpeedHQ/runner/pull/404)
- Update `PerfEvent` to also support samply format by @GuillaumeLagrange
- Use isolation for with samply by @GuillaumeLagrange
- Make eh_frame_hdr optional in unwind data (V4) by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Keep rolling buffer off during executor setup by @not-matthias in [#411](https://github.com/CodSpeedHQ/runner/pull/411)
- Gate memory executor behind Linux target by @not-matthias
- Enable tracking when running without IPC by @not-matthias
- Tolerate RLIMIT_MEMLOCK EPERM on modern kernels by @not-matthias
- Install libc6-dbg during valgrind setup by @not-matthias in [#394](https://github.com/CodSpeedHQ/runner/pull/394)
- Skip rustup-wrapped proxy in trace-children by @not-matthias in [#405](https://github.com/CodSpeedHQ/runner/pull/405)
- Retry streamed uploads on transient failures by @not-matthias in [#399](https://github.com/CodSpeedHQ/runner/pull/399)
- Extract unwind data for binaries without eh_frame_hdr by @not-matthias

### <!-- 10 -->💼 Other
- Drop OpenSSL, move TLS stack to rustls (#406) by @art049 in [#406](https://github.com/CodSpeedHQ/runner/pull/406)

### <!-- 2 -->🏗️ Refactor
- Split executor privilege granting into grant_privileges by @not-matthias

### <!-- 3 -->📚 Documentation
- Add unwind data version changelog by @not-matthias in [#393](https://github.com/CodSpeedHQ/runner/pull/393)

### <!-- 7 -->⚙️ Internals
- Grant memtrack file capabilities before memory tests by @not-matthias in [#407](https://github.com/CodSpeedHQ/runner/pull/407)
- Bump samply to support additional events by @GuillaumeLagrange
- Add helper script to use local versions of samply and framehop easily by @GuillaumeLagrange


## [4.17.5] - 2026-06-10

### <!-- 0 -->🚀 Features
- Add optional `mode` arg to target setup by @fargito in [#397](https://github.com/CodSpeedHQ/runner/pull/397)
- Restore DYLD_INSERT_LIBRARIES from SAMPLY_ alias by @not-matthias
- Restore DYLD_INSERT_LIBRARIES from SAMPLY_ alias by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Use %p in log file path to avoid multi-process overwrite by @not-matthias in [#381](https://github.com/CodSpeedHQ/runner/pull/381)

### <!-- 10 -->💼 Other
- Enable set -u to match go.sh by @not-matthias in [#389](https://github.com/CodSpeedHQ/runner/pull/389)

### <!-- 7 -->⚙️ Internals
- Bump samply by @not-matthias
- Bump samply to fix sigkill by @not-matthias in [#386](https://github.com/CodSpeedHQ/runner/pull/386)


## [4.17.4] - 2026-06-05

### <!-- 1 -->🐛 Bug Fixes
- Purge inherited mappings on execve to fix unknown symbols (#392) by @GuillaumeLagrange in [#392](https://github.com/CodSpeedHQ/runner/pull/392)


## [4.17.3] - 2026-06-04

### <!-- 1 -->🐛 Bug Fixes
- Compare codspeed iteration of installed valgrind by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Parse codspeed iteration from version string by @not-matthias

### <!-- 7 -->⚙️ Internals
- Log detected valgrind version by @not-matthias in [#390](https://github.com/CodSpeedHQ/runner/pull/390)


## [4.17.2] - 2026-06-04

### <!-- 0 -->🚀 Features
- Bump valgrind-codspeed to 3.26.0-0codspeed3 by @adriencaccia


## [4.17.1] - 2026-05-29

### <!-- 7 -->⚙️ Internals
- Bump samply-codspeed to disable jit classification and add fp-anchoring to unwinding (#382) by @GuillaumeLagrange in [#382](https://github.com/CodSpeedHQ/runner/pull/382)


## [4.17.0] - 2026-05-29

### <!-- 0 -->🚀 Features
- Configure samply symbol resolution env vars by @not-matthias
- Add CODSPEED_WALLTIME_PROFILER override by @not-matthias
- Make benchmark isolation profiler-driven by @not-matthias
- Add profile-based auth configuration (#366) by @art049 in [#366](https://github.com/CodSpeedHQ/runner/pull/366)
- Bump instrument-hooks to not use stubs on macos (#373) by @GuillaumeLagrange in [#373](https://github.com/CodSpeedHQ/runner/pull/373)
- Pin codspeed-go-runner installer downloads with sha256 verification by @art049 in [#362](https://github.com/CodSpeedHQ/runner/pull/362)
- Pin downloaded binaries with sha256 verification by @art049

### <!-- 1 -->🐛 Bug Fixes
- Use introspected env for memory executor by @GuillaumeLagrange
- Misleading DCE advice in setup-harness (#350) by @SuperMuel in [#350](https://github.com/CodSpeedHQ/runner/pull/350)

### <!-- 10 -->💼 Other
- Select profiler via typed CLI arg by @GuillaumeLagrange in [#379](https://github.com/CodSpeedHQ/runner/pull/379)
- Bump workspace dependencies (#370) by @art049 in [#370](https://github.com/CodSpeedHQ/runner/pull/370)

### <!-- 6 -->🧪 Testing
- Update valgrind snapshot tests by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Add taplo config file by @GuillaumeLagrange in [#363](https://github.com/CodSpeedHQ/runner/pull/363)
- Bump samply fork to use framehop-codspeed by @not-matthias
- Add retry to sha256 tests to prevent transient failures by @GuillaumeLagrange in [#375](https://github.com/CodSpeedHQ/runner/pull/375)
- Update setarch command arguments to use long options (#304) by @xtqqczze in [#304](https://github.com/CodSpeedHQ/runner/pull/304)


## [4.16.2] - 2026-05-22

### <!-- 0 -->🚀 Features
- Search NixOS debug info path by @not-matthias in [#354](https://github.com/CodSpeedHQ/runner/pull/354)
- Inherit process mapping on forks by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Flush rolling buffer when executor errors by @not-matthias in [#352](https://github.com/CodSpeedHQ/runner/pull/352)

### <!-- 7 -->⚙️ Internals
- Bump valgrind-codspeed to 3.26.0-0codspeed2 by @adriencaccia
- Fix macOS rustup cache corruption in install-rust action by @GuillaumeLagrange in [#357](https://github.com/CodSpeedHQ/runner/pull/357)
- Give each bpf-tests shard its own cache key by @not-matthias in [#358](https://github.com/CodSpeedHQ/runner/pull/358)
- Shard bpf-tests by integration test binary by @not-matthias
- Use rustup show instead of toolchain install by @GuillaumeLagrange in [#349](https://github.com/CodSpeedHQ/runner/pull/349)


## [4.16.1] - 2026-05-13

### <!-- 1 -->🐛 Bug Fixes
- Use brew-installed bash for samply on macOS by @not-matthias in [#347](https://github.com/CodSpeedHQ/runner/pull/347)
- Keep old name aliases to for deserialization purposes by @GuillaumeLagrange in [#345](https://github.com/CodSpeedHQ/runner/pull/345)
- Handle malformed token from backend better by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Move samply fork from AvalancheHQ to CodSpeedHQ by @not-matthias
- Remove the cursor hiding by @GuillaumeLagrange


## [4.16.0] - 2026-05-12

### <!-- 0 -->🚀 Features
- Bundle samply via library crate by @not-matthias
- Add samply profiler for macOS by @not-matthias
- Rename CODSPEED_PERF_ENABLED to CODSPEED_PROFILER_ENABLED by @not-matthias
- Add Profiler trait abstraction by @not-matthias
- Restore cursor on ctrl c by @GuillaumeLagrange in [#341](https://github.com/CodSpeedHQ/runner/pull/341)
- Validate tokens and repository access up front by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Disable PYTHON_PERF_JIT_SUPPORT on macOS by @not-matthias
- Use mach_absolute_time for FIFO timestamps on macOS by @not-matthias
- Use O_RDWR to open FIFOs on all Unix platforms by @not-matthias

### <!-- 10 -->💼 Other
- Make api_client the single source of truth for the auth token by @GuillaumeLagrange
- Bump gql_client to partial-data fork by @GuillaumeLagrange

### <!-- 2 -->🏗️ Refactor
- Centralize internal re-exec via InternalCommands::get_command_builder by @not-matthias in [#338](https://github.com/CodSpeedHQ/runner/pull/338)
- Rename Benchmark FIFO commands/markers to Profiler/Round by @not-matthias
- Rename Profiler::wrap to wrap_command by @not-matthias
- Share Linux profiler sysctl setup by @not-matthias
- Port PerfRunner to Profiler trait by @not-matthias
- Rename PerfMetadata to WalltimeMetadata by @not-matthias
- Move perf module under profiler/ by @not-matthias
- Rename FifoCommand::PingPerf to PingProfiler by @not-matthias
- Rename IntegrationMode::Perf to Walltime by @not-matthias

### <!-- 7 -->⚙️ Internals
- Disable profiler in macos-basic-run-test by @not-matthias
- Upload the basic run to validate auth of integration test by @GuillaumeLagrange


## [4.15.1] - 2026-05-06

### <!-- 0 -->🚀 Features
- Add a way to disable perf compression through env var by @GuillaumeLagrange in [#334](https://github.com/CodSpeedHQ/runner/pull/334)
- Do not display the comparison nudge when not in an interactive terminal by @GuillaumeLagrange in [#300](https://github.com/CodSpeedHQ/runner/pull/300)
- Display a warning when profiling generation failed by @GuillaumeLagrange
- Detect and abort on ring buffer overflow by @not-matthias in [#321](https://github.com/CodSpeedHQ/runner/pull/321)
- Grow ring buffer to 16 MiB by @not-matthias

### <!-- 7 -->⚙️ Internals
- Increase stack sampling for python by @GuillaumeLagrange in [#337](https://github.com/CodSpeedHQ/runner/pull/337)
- Replace hard coded lint job for a dedicated check action by @GuillaumeLagrange in [#320](https://github.com/CodSpeedHQ/runner/pull/320)
- Bump cpp-linter-hooks to support darwin by @GuillaumeLagrange
- Swap pre-commit action for prek by @GuillaumeLagrange
- Fix unused clippy errors in test targets on macos by @GuillaumeLagrange
- Run pre-commit hooks on macos and ubuntu-latest by @GuillaumeLagrange


## [4.15.0] - 2026-04-28

### <!-- 0 -->🚀 Features
- Revert logo changes by @GuillaumeLagrange
- Display N/A rather than NaN/inf in the benchmarks results table by @GuillaumeLagrange in [#314](https://github.com/CodSpeedHQ/runner/pull/314)
- Only wrap walltime command with sudo on linux by @GuillaumeLagrange
- Add `--with-token` flag to read token from stdin by @fargito in [#313](https://github.com/CodSpeedHQ/runner/pull/313)
- Warn when libc debug info is not found by @not-matthias in [#310](https://github.com/CodSpeedHQ/runner/pull/310)
- Resolve debug info and symbols from separate debug files by @not-matthias in [#303](https://github.com/CodSpeedHQ/runner/pull/303)

### <!-- 6 -->🧪 Testing
- Add libc debuglink/build-id fixtures by @not-matthias
- Add stripped binary and debug file test fixtures by @not-matthias

### <!-- 7 -->⚙️ Internals
- Bump exec-harness version by @adriencaccia
- Add macos basic run test by @GuillaumeLagrange in [#319](https://github.com/CodSpeedHQ/runner/pull/319)
- Remove DumpPerfMapAtExit in favor of custom dumper by @not-matthias in [#295](https://github.com/CodSpeedHQ/runner/pull/295)


## [4.14.0] - 2026-04-17

### <!-- 0 -->🚀 Features
- Stop panicking when parsing invalid perf file by @GuillaumeLagrange in [#298](https://github.com/CodSpeedHQ/runner/pull/298)
- Make the basic run only 5 rounds to make logs not crash the github page by @GuillaumeLagrange
- Represent the host OS as a  SupportedOs enum with per-executor support gates by @GuillaumeLagrange
- Bypass systemd-run usage on macos by @GuillaumeLagrange
- Add aarch64-apple-darwin to the release targets by @GuillaumeLagrange
- Collect cpu flags in system info by @GuillaumeLagrange in [#281](https://github.com/CodSpeedHQ/runner/pull/281)

### <!-- 1 -->🐛 Bug Fixes
- Fix instropected_go's behavior on macos by @GuillaumeLagrange
- Update rust crate git2 to 0.20.4 (#284) by @xtqqczze in [#284](https://github.com/CodSpeedHQ/runner/pull/284)

### <!-- 7 -->⚙️ Internals
- Move the config schema check from pre-commit to ci-only check by @GuillaumeLagrange in [#287](https://github.com/CodSpeedHQ/runner/pull/287)
- Skip tests that rely on linux behavior by @GuillaumeLagrange
- Bump instrument-hooks submodule to include stubs improvement by @GuillaumeLagrange
- Rerun exec harness build if instrument hooks sources change by @GuillaumeLagrange
- Make update-bindings.sh PWD agnostic by @GuillaumeLagrange


## [4.13.0] - 2026-03-26

### <!-- 0 -->🚀 Features
- Forward the fair-sched flag to valgrind by @GuillaumeLagrange in [#279](https://github.com/CodSpeedHQ/runner/pull/279)
- Add new cli flag --fair-sched and support for experimental flags by @GuillaumeLagrange
- Pass java options benchmark by @not-matthias
- Add snapshot test for local provider resolution by @GuillaumeLagrange
- Add `codspeed auth status`, `codspeed setup status`, and `codspeed status` commands by @GuillaumeLagrange
- Remove nerd fonts and centralize icon definition by @GuillaumeLagrange in [#272](https://github.com/CodSpeedHQ/runner/pull/272)
- Add --base argument to compare local run to another run by @GuillaumeLagrange
- Hide the cursor while running by @GuillaumeLagrange
- Print the banner in a single eprintln! call by @GuillaumeLagrange
- Add `codspeed update` command by @GuillaumeLagrange in [#275](https://github.com/CodSpeedHQ/runner/pull/275)

### <!-- 1 -->🐛 Bug Fixes
- Only hide curser after clap is done parsing cli args by @GuillaumeLagrange
- Use exact executable matching for perf unwinding mode detection by @not-matthias in [#261](https://github.com/CodSpeedHQ/runner/pull/261)
- Support spaces in base injected env by @not-matthias
- Fix error when running outside of git repository by @GuillaumeLagrange in [#268](https://github.com/CodSpeedHQ/runner/pull/268)
- Resolve working_directory relative to config file, not CWD by @GuillaumeLagrange in [#270](https://github.com/CodSpeedHQ/runner/pull/270)
- Do not run teardown if executor's run failed by @GuillaumeLagrange

### <!-- 2 -->🏗️ Refactor
- Extract `parse_repository_from_remote` into shared helpers by @GuillaumeLagrange
- Move the benchmark display helpers to the upload module by @GuillaumeLagrange in [#273](https://github.com/CodSpeedHQ/runner/pull/273)
- Extract config discovery into `DiscoveredProjectConfig` by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Use frame-pointer unwinding with Java by @not-matthias
- Add basic basic end to end invocation by @GuillaumeLagrange in [#274](https://github.com/CodSpeedHQ/runner/pull/274)


## [4.12.1] - 2026-03-20

### <!-- 7 -->⚙️ Internals
- Bump memtrack version by @adriencaccia


## [4.12.0] - 2026-03-19

### <!-- 0 -->🚀 Features
- Set NODE_OPTIONS to get perf map from node by @GuillaumeLagrange in [#267](https://github.com/CodSpeedHQ/runner/pull/267)
- Disable node instrospection for exec-harness by @GuillaumeLagrange
- Support CODSPEED_MEMTRACK_BINARIES for static allocator discovery by @not-matthias
- Gracefully handle logs from the runner while rolling buffer is active by @GuillaumeLagrange
- Add `--show-full-output` to bypass the new rolling buffer by @GuillaumeLagrange
- Add a spinner while waiting for results by @GuillaumeLagrange
- Clean up group headers and emoji usage, make the executor title not dim after run by @GuillaumeLagrange
- Add rolling buffer to display logs from executors by @GuillaumeLagrange
- Polish impact reporting and upload feedback by @art049
- Add color-coded metrics to benchmark result tables by @art049
- Enhance local logger with richer visual hierarchy by @art049
- Style the ASCII banner with CodSpeed orange by @GuillaumeLagrange
- Enforce CodSpeed CLI as single source of truth for all measurements by @art049
- Add optimize and setup-harness skills by @art049
- Add the cursor plugin by @art049
- Check if user is logged in before doing a local run by @GuillaumeLagrange in [#263](https://github.com/CodSpeedHQ/runner/pull/263)
- Skip respository resolve with `--skip-upload` by @GuillaumeLagrange
- Use an enum and fix schema for entry/entrypoint by @GuillaumeLagrange in [#260](https://github.com/CodSpeedHQ/runner/pull/260)
- Accept a mix of entrypoint and exec targets in project config by @GuillaumeLagrange
- Introduce OrchestratorConfig and ExecutorConfig by @GuillaumeLagrange
- Unify run_part_id suffix computation between ci providers and local by @GuillaumeLagrange
- Add the claude plugin by @art049
- Add local_data to upload metadata by @GuillaumeLagrange
- Use repositoryOverview resolver rather than repository by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Use fp unwinding mode when running `go test` by @GuillaumeLagrange in [#269](https://github.com/CodSpeedHQ/runner/pull/269)
- Improve error message when no benchmarks are found by @GuillaumeLagrange in [#264](https://github.com/CodSpeedHQ/runner/pull/264)

### <!-- 2 -->🏗️ Refactor
- Extract shared test helpers for compile and track by @not-matthias
- Pass extra env via config instead of unsafe set_var by @not-matthias
- Remove the closure argument to poll in favor of polling options by @GuillaumeLagrange
- Move EXEC_HARNESS_VERSION and EXEC_HARNESS_COMMAND to orchestrator mod by @GuillaumeLagrange
- Flatten orchestrator execution loop over (command, mode) pairs by @GuillaumeLagrange
- Introduce Orchestrator to support multi-mode execution by @GuillaumeLagrange in [#259](https://github.com/CodSpeedHQ/runner/pull/259)
- Consolidate poll_results into upload module by @GuillaumeLagrange

### <!-- 3 -->📚 Documentation
- Add architecture graph by @GuillaumeLagrange

### <!-- 6 -->🧪 Testing
- Add spawn wrapper integration test for static allocator discovery by @not-matthias in [#266](https://github.com/CodSpeedHQ/runner/pull/266)

### <!-- 7 -->⚙️ Internals
- Bump linux-perf-data to use upstream version by @GuillaumeLagrange in [#271](https://github.com/CodSpeedHQ/runner/pull/271)
- Remove lazy_static in favor of LazyLock by @GuillaumeLagrange in [#265](https://github.com/CodSpeedHQ/runner/pull/265)
- Rename skill directories with codspeed prefix by @art049
- Move architecture docs out of this repo by @GuillaumeLagrange in [#262](https://github.com/CodSpeedHQ/runner/pull/262)
- Typo in plugin description by @art049


## [4.11.1] - 2026-02-26

### <!-- 7 -->⚙️ Internals
- Pin all actions (#250) by @art049 in [#250](https://github.com/CodSpeedHQ/runner/pull/250)
- Bump nix to 0.31.1 (#247) by @3v1n0 in [#247](https://github.com/CodSpeedHQ/runner/pull/247)


## [4.11.0] - 2026-02-23

### <!-- 0 -->🚀 Features
- Collect debug info by pid by @GuillaumeLagrange in [#240](https://github.com/CodSpeedHQ/runner/pull/240)
- Skip tests requiring sudo if `GITHUB_ACTIONS` is not set by @GuillaumeLagrange
- Deduplicate symbol maps, unwind_data and debug info by @GuillaumeLagrange
- Use bench_pids filters when harvesting symbols from perf file by @GuillaumeLagrange
- Add new fields to perf metadata by @GuillaumeLagrange in [#246](https://github.com/CodSpeedHQ/runner/pull/246)
- Always try to attach to libc-compatible API by @not-matthias
- Support tcmalloc by @not-matthias
- Support more standard allocation APIs by @not-matthias
- Add tracegrind support as an alternative simulation tool by @art049 in [#236](https://github.com/CodSpeedHQ/runner/pull/236)

### <!-- 1 -->🐛 Bug Fixes
- Re-add perf map colection removed by mistake by @GuillaumeLagrange in [#251](https://github.com/CodSpeedHQ/runner/pull/251)

### <!-- 2 -->🏗️ Refactor
- Use common lib paths for all allocators by @not-matthias

### <!-- 7 -->⚙️ Internals
- Bump exec-harness version by @adriencaccia
- Remove outdated allocator check by @not-matthias in [#241](https://github.com/CodSpeedHQ/runner/pull/241)
- Add tcmalloc test by @not-matthias


## [4.10.6] - 2026-02-09

### <!-- 0 -->🚀 Features
- Force necessary flags for `go run` in introspected go by @GuillaumeLagrange in [#238](https://github.com/CodSpeedHQ/runner/pull/238)
- Bump the stack size for python by @GuillaumeLagrange
- Make python generate perf maps in exec-harness analysis by @GuillaumeLagrange
- Harvest python perf maps after parsing perf data by @GuillaumeLagrange
- Allow memory instrument with exec-harness's integration hook by @GuillaumeLagrange
- Use the new instrument-hooks bindings rather than codspeed core by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Panic if integration doesn't support memory profiling by @not-matthias in [#239](https://github.com/CodSpeedHQ/runner/pull/239)
- Allow memtrack caching by resetting .cargo permissions by @not-matthias in [#237](https://github.com/CodSpeedHQ/runner/pull/237)
- Search build directories in sub-folders by @not-matthias
- Handle working-directory option by @not-matthias
- Improve simulation script support and detect subprocesses by @GuillaumeLagrange

### <!-- 2 -->🏗️ Refactor
- Move common perf-map utility outside of valgrind helpers by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Bump memtrack version by @adriencaccia
- Add debug logs for harvested bench pids by @GuillaumeLagrange
- Update wording in build.rs by @GuillaumeLagrange in [#235](https://github.com/CodSpeedHQ/runner/pull/235)
- Use tokio::fs when harvesting perf maps from pids by @GuillaumeLagrange
- Import instrument-hooks bindings from codspeed-rust by @GuillaumeLagrange
- Move small snapshot files out of Git LFS by @art049


## [4.10.5] - 2026-02-06

### <!-- 0 -->🚀 Features
- Support codspeed-node memory profiling by @not-matthias in [#228](https://github.com/CodSpeedHQ/runner/pull/228)

### <!-- 1 -->🐛 Bug Fixes
- Check benchmark URIs rather than memtrack events by @not-matthias in [#230](https://github.com/CodSpeedHQ/runner/pull/230)
- Do not error out if no head report is present after local run by @GuillaumeLagrange in [#233](https://github.com/CodSpeedHQ/runner/pull/233)


## [4.10.4] - 2026-02-02

### <!-- 0 -->🚀 Features
- Check for repository existence before run in local runs by @GuillaumeLagrange in [#229](https://github.com/CodSpeedHQ/runner/pull/229)
- Support pytest-codspeed memory profiling by @not-matthias in [#225](https://github.com/CodSpeedHQ/runner/pull/225)
- Attach to different jemalloc prefixed functions by @not-matthias
- Support tracking `libstdc++` by @not-matthias
- Track `posix_memalign` by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Check non-default allocators first by @not-matthias
- Reset owernship by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Use standard allocation API across allocators by @not-matthias in [#212](https://github.com/CodSpeedHQ/runner/pull/212)

### <!-- 7 -->⚙️ Internals
- Use snapshots for c tests by @not-matthias
- Only run tests in CI by @not-matthias
- Use single thread for tests to avoid opening too many files by @not-matthias
- Add cpp allocator test by @not-matthias
- Add rust allocator tests by @not-matthias
- Allow tracking statically linked allocators in tests by @not-matthias


## [4.10.3] - 2026-01-29

### <!-- 1 -->🐛 Bug Fixes
- Deserialize memory results as integer by @not-matthias in [#227](https://github.com/CodSpeedHQ/runner/pull/227)
- Use a BufWriter to write perf.metadata by @GuillaumeLagrange in [#226](https://github.com/CodSpeedHQ/runner/pull/226)


## [4.10.2] - 2026-01-29

### <!-- 0 -->🚀 Features
- Improve efficiency of parse_perf_file by @GuillaumeLagrange
- Parse the perf file memory mappings by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Remove very spammy trace logs by @GuillaumeLagrange in [#224](https://github.com/CodSpeedHQ/runner/pull/224)

### <!-- 7 -->⚙️ Internals
- Remove useless conversions. by @GuillaumeLagrange


## [4.10.1] - 2026-01-28

### <!-- 0 -->🚀 Features
- Implement `codspeed use` to set mode for shell session by @GuillaumeLagrange in [#221](https://github.com/CodSpeedHQ/runner/pull/221)
- Show codspeed banner in CI when exec_harness is used by @GuillaumeLagrange
- Improve the result table display (#217) by @art049 in [#217](https://github.com/CodSpeedHQ/runner/pull/217)

### <!-- 1 -->🐛 Bug Fixes
- Initialize tracker before spawning sub-process by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Restructure event handling with a common header and improve event parsing by @not-matthias
- Create a module for shared structs between `exec` and `run` by @GuillaumeLagrange
- Remove logic from the run module by @GuillaumeLagrange
- Move the cli related module inside a cli module by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Bump memtrack version by @adriencaccia
- Turn warning about overwritten unwind_data into debug logs by @GuillaumeLagrange in [#223](https://github.com/CodSpeedHQ/runner/pull/223)
- Fix cargo check on macOs by @adriencaccia
- Remove `codspeed use` without argument in favor of `codspeed show` by @GuillaumeLagrange in [#222](https://github.com/CodSpeedHQ/runner/pull/222)
- Add clang-format pre-commit hook by @not-matthias in [#219](https://github.com/CodSpeedHQ/runner/pull/219)
- Save both old and new addr for `realloc` event by @not-matthias


## [4.10.0] - 2026-01-26

### <!-- 0 -->🚀 Features
- Add pre-commit check to sync schema with code by @GuillaumeLagrange
- Add binary to generate project config schema by @GuillaumeLagrange
- Add command aliases by @art049 in [#216](https://github.com/CodSpeedHQ/runner/pull/216)
- Improve readme by @art049 in [#214](https://github.com/CodSpeedHQ/runner/pull/214)

### <!-- 1 -->🐛 Bug Fixes
- Rename `targets` to `benchmarks` in the project_config to match spec by @GuillaumeLagrange in [#220](https://github.com/CodSpeedHQ/runner/pull/220)
- Use child process instead of pid/perf fifo for FIFO health check by @not-matthias in [#201](https://github.com/CodSpeedHQ/runner/pull/201)
- Make FIFO cancel-safe by @not-matthias
- Dont run health check in hot path by @not-matthias
- Update warning message format for go runner installation by @not-matthias in [#218](https://github.com/CodSpeedHQ/runner/pull/218)
- Tweaked exec-harness build for gcc15+ by @art049

### <!-- 2 -->🏗️ Refactor
- Move the whole runner logic under `lib.rs` to add other binaries by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Add cancel-safety test for FIFO by @not-matthias
- Remove cargo check from pre-commit by @GuillaumeLagrange in [#215](https://github.com/CodSpeedHQ/runner/pull/215)
- Remove runner_mode from project config by @GuillaumeLagrange


## [4.9.0] - 2026-01-23

### <!-- 0 -->🚀 Features
- Flatten the walltime options in the yaml by @GuillaumeLagrange in [#211](https://github.com/CodSpeedHQ/runner/pull/211)
- Add go-runner-version CLI argument by @not-matthias in [#213](https://github.com/CodSpeedHQ/runner/pull/213)
- Add `allow_empty` in upload metadata by @fargito in [#208](https://github.com/CodSpeedHQ/runner/pull/208)
- No longer warn on missing results by @fargito
- Clean-up the build script by @GuillaumeLagrange
- Bail when used with a statically linked binary by @GuillaumeLagrange
- Embed the preload library in the binary by @GuillaumeLagrange
- Add a codspeed_preload library for valgrind instrumentation by @GuillaumeLagrange
- Print command under test before running it by @GuillaumeLagrange
- Skip upload if `--allow-empty` is set and no results were produced by @fargito in [#205](https://github.com/CodSpeedHQ/runner/pull/205)

### <!-- 1 -->🐛 Bug Fixes
- Follow frames until we find a non inlined functions in debug info by @GuillaumeLagrange in [#202](https://github.com/CodSpeedHQ/runner/pull/202)

### <!-- 2 -->🏗️ Refactor
- Move the preload_file management to its own module by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Bump exec-harness version by @adriencaccia
- Remove the "Fetching the results" log group by @GuillaumeLagrange
- Make logs text only by @GuillaumeLagrange
- Make the runner less verbose in info logs by @GuillaumeLagrange
- Revamp readme by @art049 in [#178](https://github.com/CodSpeedHQ/runner/pull/178)
- Replace CodSpeedHQ/runner with CodSpeedHQ/codspeed by @art049 in [#210](https://github.com/CodSpeedHQ/runner/pull/210)
- Build exec-harness in gnu for release by @GuillaumeLagrange in [#209](https://github.com/CodSpeedHQ/runner/pull/209)
- Change arm runner by @GuillaumeLagrange
- Move back the received command log to trace by @GuillaumeLagrange


## [4.8.2] - 2026-01-21

### <!-- 1 -->🐛 Bug Fixes
- Check whether artifact contains any elements by @not-matthias in [#204](https://github.com/CodSpeedHQ/runner/pull/204)


## [4.8.1] - 2026-01-21

### <!-- 0 -->🚀 Features
- Check if memtrack produced artifacts by @not-matthias in [#195](https://github.com/CodSpeedHQ/runner/pull/195)
- Require minimum protocol version for memtrack by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Add explicit min version check for memory executor by @not-matthias in [#203](https://github.com/CodSpeedHQ/runner/pull/203)


## [4.8.0] - 2026-01-20

### <!-- 0 -->🚀 Features
- Allow defining targets in codspeed yaml by @GuillaumeLagrange in [#197](https://github.com/CodSpeedHQ/runner/pull/197)
- Add an stdin mode to provide multiple commands by @GuillaumeLagrange
- Add a run index suffix by @fargito in [#199](https://github.com/CodSpeedHQ/runner/pull/199)
- Make the config less strict about its config by @GuillaumeLagrange in [#198](https://github.com/CodSpeedHQ/runner/pull/198)
- Add support for analysis mode with memory instrument by @GuillaumeLagrange
- Reduce shared fifo timeout to end executor runs faster after the program has ended by @GuillaumeLagrange in [#193](https://github.com/CodSpeedHQ/runner/pull/193)
- Use a bufwriter to save unwind data by @GuillaumeLagrange
- Support dynamically and statically linked allocators by @not-matthias
- Track `memalign` calls by @not-matthias
- Accept IPC before creating tracker to avoid timeouts by @not-matthias
- Add integration tests for complex cli commands by @GuillaumeLagrange
- Add the full command to the uri and handle hyphens better by @GuillaumeLagrange
- Add yaml project config discovery and loading by @GuillaumeLagrange in [#189](https://github.com/CodSpeedHQ/runner/pull/189)
- Implement the walltime benchmarking algorithm by @GuillaumeLagrange
- Use rayon to collect perf walltime data by @GuillaumeLagrange
- Handle memory executor when displaying results by @GuillaumeLagrange in [#190](https://github.com/CodSpeedHQ/runner/pull/190)
- Do not draw a table if there is only one benchmark by @GuillaumeLagrange
- Stop using the deprecated `time` field and use `value` instead by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Fix behavior when multiple benchmarks are ran by @GuillaumeLagrange
- Simplify `run_part_id` computation by @fargito in [#200](https://github.com/CodSpeedHQ/runner/pull/200)
- Write perf map all at once instead of line by line by @GuillaumeLagrange
- Drop privileges when running commands under sudo by @not-matthias
- Make walltime results stat computation the same as pytest-codspeed by @GuillaumeLagrange in [#185](https://github.com/CodSpeedHQ/runner/pull/185)

### <!-- 2 -->🏗️ Refactor
- Move project config structs to interfaces mod by @GuillaumeLagrange
- Move all walltime benchmarking to its dedicated module by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Bump memtrack version by @adriencaccia
- Ignore .codspeed for exec-harness output by @GuillaumeLagrange
- Remove useless clone derive for project config by @GuillaumeLagrange
- Cleanup output by @not-matthias in [#196](https://github.com/CodSpeedHQ/runner/pull/196)
- Use simulation in codspeed action by @GuillaumeLagrange in [#194](https://github.com/CodSpeedHQ/runner/pull/194)
- Cache benchmark executable by @GuillaumeLagrange
- Add prelude and remove linter dead_code suppression by @GuillaumeLagrange
- Reduce logs verbosity of debug info and perf file serialization by @GuillaumeLagrange
- Remove unused execve event by @not-matthias in [#192](https://github.com/CodSpeedHQ/runner/pull/192)
- Add prelude by @not-matthias
- Print number of events written to disk by @not-matthias
- Switch to rust-cache to cache builds of the installed workspace binaries by @GuillaumeLagrange in [#191](https://github.com/CodSpeedHQ/runner/pull/191)
- Install exec-harness before runner tests tests by @GuillaumeLagrange
- Remove double metadata information by @GuillaumeLagrange
- Add link to relevant issue for codspeed-rust metadata by @GuillaumeLagrange
- Use fork supporting compressed events for linux-perf-data by @GuillaumeLagrange
- Run exec-harness tests in separate CI job to prevent fifo issues by @GuillaumeLagrange
- Downgrade flate because 1.1.7 was yanked by @GuillaumeLagrange


## [4.7.0] - 2026-01-12

### <!-- 0 -->🚀 Features
- Add l2d cache events to perf command by @GuillaumeLagrange in [#188](https://github.com/CodSpeedHQ/runner/pull/188)


## [4.6.0] - 2026-01-07

### <!-- 0 -->🚀 Features
- Check for perf compression and enable multi-events conditionally by @GuillaumeLagrange
- Enable perf data compression by @art049
- Add more events to perf monitoring by @GuillaumeLagrange
- Add zstd compression support by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Do not cat stdout from command to pipe.data by @GuillaumeLagrange in [#182](https://github.com/CodSpeedHQ/runner/pull/182)
- Drain events arriving after process terminated by @not-matthias
- Support non-x86 libc paths by @not-matthias in [#183](https://github.com/CodSpeedHQ/runner/pull/183)

### <!-- 7 -->⚙️ Internals
- Add instructions event, and use runner_shared for monitored events by @GuillaumeLagrange in [#154](https://github.com/CodSpeedHQ/runner/pull/154)
- Bump memtrack version by @not-matthias in [#187](https://github.com/CodSpeedHQ/runner/pull/187)
- Prevent gh release edit from automatically setting release as latest by @GuillaumeLagrange in [#186](https://github.com/CodSpeedHQ/runner/pull/186)
- Add memtrack serialization benchmark by @not-matthias in [#184](https://github.com/CodSpeedHQ/runner/pull/184)


## [4.5.2] - 2025-12-23

### <!-- 0 -->🚀 Features
- Update release flow to make sure only runner releases are marked as latest (#180) by @GuillaumeLagrange in [#180](https://github.com/CodSpeedHQ/runner/pull/180)
- Improve `UNAUTHENTICATED` error message by @fargito in [#181](https://github.com/CodSpeedHQ/runner/pull/181)

### <!-- 7 -->⚙️ Internals
- Bump cargo dist to 0.30.3 by @art049


## [4.5.1] - 2025-12-22

### <!-- 1 -->🐛 Bug Fixes
- Filter out arm debugging symbols by @GuillaumeLagrange in [#179](https://github.com/CodSpeedHQ/runner/pull/179)


## [4.5.0] - 2025-12-19

### <!-- 0 -->🚀 Features
- Remove projects query from the exec polling by @GuillaumeLagrange in [#173](https://github.com/CodSpeedHQ/runner/pull/173)
- Fetch project from API when running outside of git repo by @GuillaumeLagrange
- Add get or create project repository query by @GuillaumeLagrange
- Automatically install exec-harness for exec subcommand by @GuillaumeLagrange
- Auto install codspeed-memtrack during executor setup by @GuillaumeLagrange
- Serialize events serially to allow streamed decoding by @not-matthias in [#172](https://github.com/CodSpeedHQ/runner/pull/172)
- Parse perf file for memmap events instead of relying on /proc/pid/maps by @GuillaumeLagrange
- Use the projects upload enpdoint in exec command by @GuillaumeLagrange
- Add exec subcommand and refactor run subcommand by @GuillaumeLagrange
- Add exec-harness binary by @GuillaumeLagrange
- Add memory executor by @not-matthias
- Add memtrack crate by @not-matthias
- Add artifact types by @not-matthias
- Add shared fifo by @not-matthias
- Add new fifo commands by @not-matthias
- Support simulation for free-threaded python by @adriencaccia in [#167](https://github.com/CodSpeedHQ/runner/pull/167)

### <!-- 1 -->🐛 Bug Fixes
- Filter out empty named symbols when building perf-map by @GuillaumeLagrange in [#176](https://github.com/CodSpeedHQ/runner/pull/176)
- Do not break support for no reason when changing integration hooks protocol version by @GuillaumeLagrange in [#175](https://github.com/CodSpeedHQ/runner/pull/175)
- Remove dirty retry on timeout and simply increase timeout for GQL client by @GuillaumeLagrange
- Stop hanging indefinitely if process fails to start in memory executor by @GuillaumeLagrange in [#171](https://github.com/CodSpeedHQ/runner/pull/171)
- Remove the password prompt from the run_with_sudo dialog by @GuillaumeLagrange
- Collect events in thread to avoid mutex overhead by @not-matthias
- Convert events in thread to avoid blocking at the end by @not-matthias
- Compress only when size exceeds threshold by @not-matthias
- Forward environment in memory executor by @not-matthias
- Fix plan test in CI by @GuillaumeLagrange in [#165](https://github.com/CodSpeedHQ/runner/pull/165)
- Prevent nextest from running valgrind and memcheck concurrently by @GuillaumeLagrange
- Stop ignoring samples by @GuillaumeLagrange
- Use correct name for unwind_data trait declaration by @GuillaumeLagrange
- Stop filtering out zero sized symbol by @GuillaumeLagrange
- Request OIDC token after creating profile archive by @fargito in [#170](https://github.com/CodSpeedHQ/runner/pull/170)
- Remove snapshots that were not part of lfs by @not-matthias in [#166](https://github.com/CodSpeedHQ/runner/pull/166)
- Always print memory mapping logs by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Create a dedicated execution_context that holds runtime information by @GuillaumeLagrange
- Move executor and instruments modules out of `run` module by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Ignore some tags in the changelog by @adriencaccia
- Bump protocol version by @not-matthias in [#174](https://github.com/CodSpeedHQ/runner/pull/174)
- Add CONTRIBUTING.md by @GuillaumeLagrange
- Add cargo-dist arguments for release by @GuillaumeLagrange
- Reset exec-harness and memtrack crate versions to 1.0.0 ahead of first release by @GuillaumeLagrange
- Switch to pr run mode plan only for pr by @GuillaumeLagrange
- Add test to ensure path is properly forwarded by @not-matthias in [#169](https://github.com/CodSpeedHQ/runner/pull/169)
- Make the exec command work outside of git repos by @GuillaumeLagrange
- Do not publish memtrack to crates.io by @adriencaccia
- Dont run valgrind and memory tests at the same time by @not-matthias in [#164](https://github.com/CodSpeedHQ/runner/pull/164)
- Add test-log to see output on failures by @not-matthias
- Add workspace dependencies by @not-matthias


## [4.4.1] - 2025-11-21

### <!-- 0 -->🚀 Features
- Display oidc as announcement by @fargito
- Add --allow-empty run option by @GuillaumeLagrange in [#160](https://github.com/CodSpeedHQ/runner/pull/160)

### <!-- 1 -->🐛 Bug Fixes
- Do not espace trailing newlines in logger by @fargito
- Make multiline logs appear correctly in summary by @fargito in [#162](https://github.com/CodSpeedHQ/runner/pull/162)
- Request OIDC token just before upload by @fargito
- Update docs links to oidc by @fargito in [#159](https://github.com/CodSpeedHQ/runner/pull/159)


## [4.4.0] - 2025-11-19

### <!-- 0 -->🚀 Features
- Add support for oidc token authentication by @fargito in [#156](https://github.com/CodSpeedHQ/runner/pull/156)
- Accept simulation as runner mode by @GuillaumeLagrange in [#152](https://github.com/CodSpeedHQ/runner/pull/152)
- Add a comment explaining why we do not check for emptiness in valgrind teardown by @GuillaumeLagrange in [#157](https://github.com/CodSpeedHQ/runner/pull/157)
- Validate walltime results before uploading by @GuillaumeLagrange
- Import walltime_results from monorepo by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Dont start perf unless it's not already started by @not-matthias in [#158](https://github.com/CodSpeedHQ/runner/pull/158)
- Use a line buffer when reading stdout/stderr streams by @GuillaumeLagrange

### <!-- 7 -->⚙️ Internals
- Update AGENTS.md to use cargo nextest if available by @GuillaumeLagrange


## [4.3.4] - 2025-11-10

### <!-- 0 -->🚀 Features
- Make `get_commit_hash` different based on the provider by @GuillaumeLagrange in [#151](https://github.com/CodSpeedHQ/runner/pull/151)

### <!-- 1 -->🐛 Bug Fixes
- Use GITHUB_WORKSPACE env var when computing root path by @GuillaumeLagrange
- Ensure perf also fails when the command fails by @not-matthias in [#150](https://github.com/CodSpeedHQ/runner/pull/150)
- Ensure working directory is used when running the cmd by @not-matthias
- Use debug! instead of println for debug data by @art049


## [4.3.3] - 2025-11-07

### <!-- 1 -->🐛 Bug Fixes
- Run cp with bash to expand glob patterns by @not-matthias in [#148](https://github.com/CodSpeedHQ/runner/pull/148)


## [4.3.2] - 2025-11-07

### <!-- 0 -->🚀 Features
- Update valgrind codspeed to 3.26.0-0codspeed0 by @adriencaccia in [#147](https://github.com/CodSpeedHQ/runner/pull/147)
- Add --config-name argument to allow multiple configs by @GuillaumeLagrange in [#145](https://github.com/CodSpeedHQ/runner/pull/145)
- Output perf data directly to profile folder by @GuillaumeLagrange in [#138](https://github.com/CodSpeedHQ/runner/pull/138)
- Emit perf data in pipe mode by @art049
- Properly handle sudo with a command builder (#143) by @art049 in [#143](https://github.com/CodSpeedHQ/runner/pull/143)

### <!-- 7 -->⚙️ Internals
- Use info instead of warn for some cache and valgrind setup logs by @adriencaccia in [#142](https://github.com/CodSpeedHQ/runner/pull/142)


## [4.3.1] - 2025-10-24

### <!-- 0 -->🚀 Features
- Enable read-inline-info to support inlined frames by @not-matthias in [#139](https://github.com/CodSpeedHQ/runner/pull/139)

### <!-- 1 -->🐛 Bug Fixes
- Sudo behavior when root or not available (#141) by @art049 in [#141](https://github.com/CodSpeedHQ/runner/pull/141)


## [4.3.0] - 2025-10-23

### <!-- 0 -->🚀 Features
- Allow shorthand for selecting the mode by @art049
- Improve results display when running locally by @art049
- Bump to valgrind-codspeed 3.25.1-3codspeed2 by @art049 in [#137](https://github.com/CodSpeedHQ/runner/pull/137)
- Allow wider range of valgrind codspeed version usage by @art049
- Automatically open the auth URL by @art049 in [#133](https://github.com/CodSpeedHQ/runner/pull/133)
- Proper interactive sudo support by @art049
- Dump debug info of loaded modules by @not-matthias in [#128](https://github.com/CodSpeedHQ/runner/pull/128)

### <!-- 1 -->🐛 Bug Fixes
- Dont immediately add load_bias to symbol offset by @not-matthias

### <!-- 7 -->⚙️ Internals
- Fix fmt error by @adriencaccia


## [4.2.1] - 2025-10-17

### <!-- 0 -->🚀 Features
- Use a prime number as frequency to avoid synchronization with periodic tasks by @adriencaccia

### <!-- 1 -->🐛 Bug Fixes
- Ensure perf is always found on the machine by @adriencaccia in [#132](https://github.com/CodSpeedHQ/runner/pull/132)
- Correctly check if perf is installed by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Add a metadata file in the cache that lists the installed packages by @adriencaccia


## [4.2.0] - 2025-10-16

### <!-- 0 -->🚀 Features
- Allow caching installed executor instruments on ubuntu/debian by @GuillaumeLagrange in [#129](https://github.com/CodSpeedHQ/runner/pull/129)
- Automatically compress archive if profile folder is above a certain threshold by @GuillaumeLagrange

### <!-- 1 -->🐛 Bug Fixes
- Bump git2 to latest to support sparse checkout by @adriencaccia in [#131](https://github.com/CodSpeedHQ/runner/pull/131)

### <!-- 7 -->⚙️ Internals
- Make fifo command dump trace level by @GuillaumeLagrange in [#130](https://github.com/CodSpeedHQ/runner/pull/130)


## [4.1.1] - 2025-10-06

### <!-- 1 -->🐛 Bug Fixes
- Decrease stack sampling size for python (#125) by @not-matthias in [#125](https://github.com/CodSpeedHQ/runner/pull/125)
- Break when parsing invalid command by @not-matthias in [#122](https://github.com/CodSpeedHQ/runner/pull/122)


## [4.1.0] - 2025-10-02

### <!-- 0 -->🚀 Features
- Add timestamp to unwind data by @not-matthias in [#120](https://github.com/CodSpeedHQ/runner/pull/120)
- Add unwind data v2 format with base_svma by @not-matthias
- Add perf v2 support by @not-matthias in [#119](https://github.com/CodSpeedHQ/runner/pull/119)
- Add runner-shared crate by @not-matthias
- Add content encoding to upload metadata by @adriencaccia
- Do not compress profile archive for walltime runs by @adriencaccia
- Detect stack size at runtime by @not-matthias in [#103](https://github.com/CodSpeedHQ/runner/pull/103)
- Add unwind data tests by @not-matthias
- Run python with perf jit dump by @not-matthias

### <!-- 1 -->🐛 Bug Fixes
- Use shared elf_helper for unwind and symbol information by @not-matthias
- Cargo clippy lints by @not-matthias
- Only enable debug logs GH action is debugged by @not-matthias in [#118](https://github.com/CodSpeedHQ/runner/pull/118)
- Forward go runner exit status by @not-matthias in [#115](https://github.com/CodSpeedHQ/runner/pull/115)
- Ignore statically linked python by @not-matthias
- Codspeed debug check by @not-matthias
- Create perf map for jitdump by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Store upload metadata latest version in a const by @adriencaccia in [#117](https://github.com/CodSpeedHQ/runner/pull/117)
- Refactor profile-archive by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Fix the release commit message by @art049
- Make runner-shared not publishable by @art049
- Add debug log for /proc/<pid>/maps by @not-matthias


## [4.0.1] - 2025-09-09

### <!-- 1 -->🐛 Bug Fixes
- Url for codspeed-go-runner installer by @not-matthias in [#112](https://github.com/CodSpeedHQ/runner/pull/112)


## [4.0.0] - 2025-09-01

### <!-- 0 -->🚀 Features
- Make perf enabled by default by @GuillaumeLagrange in [#110](https://github.com/CodSpeedHQ/runner/pull/110)
- Make runner mode argument mandatory by @GuillaumeLagrange
- Use introspected node in walltime mode by @GuillaumeLagrange in [#108](https://github.com/CodSpeedHQ/runner/pull/108)
- Add instrumented go shell script by @not-matthias in [#102](https://github.com/CodSpeedHQ/runner/pull/102)

### <!-- 1 -->🐛 Bug Fixes
- Compute proper load bias by @not-matthias in [#107](https://github.com/CodSpeedHQ/runner/pull/107)
- Increase timeout for first perf ping by @GuillaumeLagrange
- Prevent running with valgrind by @not-matthias in [#106](https://github.com/CodSpeedHQ/runner/pull/106)

### <!-- 2 -->🏗️ Refactor
- Change go-runner binary name by @not-matthias in [#111](https://github.com/CodSpeedHQ/runner/pull/111)

### <!-- 7 -->⚙️ Internals
- Add AGENTS.md by @GuillaumeLagrange


## [3.8.1] - 2025-08-25

### <!-- 1 -->🐛 Bug Fixes
- Dont show error when libpython is not found by @not-matthias

### <!-- 2 -->🏗️ Refactor
- Improve conditional compilation in get_pipe_open_options by @art049 in [#100](https://github.com/CodSpeedHQ/runner/pull/100)

### <!-- 7 -->⚙️ Internals
- Change log level to warn for venv_compat error by @not-matthias in [#104](https://github.com/CodSpeedHQ/runner/pull/104)


## [3.8.0] - 2025-07-18

### <!-- 1 -->🐛 Bug Fixes
- Adjust offset for symbols of module loaded at preferred base by @not-matthias in [#97](https://github.com/CodSpeedHQ/runner/pull/97)
- Run with --scope to allow perf to trace the benchmark process by @not-matthias
- Run with bash to support complex scripts by @not-matthias
- Execute pre- and post-bench scripts for non-perf walltime runner by @not-matthias in [#96](https://github.com/CodSpeedHQ/runner/pull/96)

### <!-- 2 -->🏗️ Refactor
- Process memory mappings in separate function by @not-matthias

### <!-- 7 -->⚙️ Internals
- Add debug logs for perf.map collection by @not-matthias
- Add complex cmd and env tests by @not-matthias


## [3.7.0] - 2025-07-08

### <!-- 0 -->🚀 Features
- Add pre- and post-benchmark scripts by @not-matthias
- Add cli args for perf by @not-matthias in [#94](https://github.com/CodSpeedHQ/runner/pull/94)

### <!-- 1 -->🐛 Bug Fixes
- Forward environment to systemd-run cmd by @not-matthias
- Only panic in upload for non-existing integration by @not-matthias
- Multi-line commands in valgrind by @not-matthias
- Symlink libpython doesn't work for statically linked python by @not-matthias in [#89](https://github.com/CodSpeedHQ/runner/pull/89)
- Run perf with sudo; support systemd-run for non-perf walltime by @not-matthias
- Use correct path for unwind info by @not-matthias

### <!-- 7 -->⚙️ Internals
- Add executor tests by @not-matthias in [#95](https://github.com/CodSpeedHQ/runner/pull/95)
- Add log to detect invalid origin url by @not-matthias
- Upgrade to edition 2024 by @not-matthias
- Add debug logs for proc maps by @not-matthias in [#88](https://github.com/CodSpeedHQ/runner/pull/88)


## [3.6.1] - 2025-06-16

### <!-- 0 -->🚀 Features
- Run benchmark with systemd (for optional cpu isolation) by @not-matthias in [#86](https://github.com/CodSpeedHQ/runner/pull/86)

### <!-- 1 -->🐛 Bug Fixes
- Only show perf output at debug or trace level by @not-matthias in [#87](https://github.com/CodSpeedHQ/runner/pull/87)


## [3.6.0] - 2025-06-10

### <!-- 0 -->🚀 Features
- Allow setting upload url via env var for convenience by @GuillaumeLagrange in [#85](https://github.com/CodSpeedHQ/runner/pull/85)
- Send unknown cpu_brand when it is not recognized by @adriencaccia
- Allow only running the benchmarks, and only uploading the results by @GuillaumeLagrange in [#81](https://github.com/CodSpeedHQ/runner/pull/81)
- Install perf on setup by @not-matthias
- Add perf integration for python by @not-matthias
- Add perf integration for rust by @not-matthias
- Add fifo ipc by @not-matthias
- Use custom time formatting to be in line with the rest of CodSpeed by @GuillaumeLagrange in [#77](https://github.com/CodSpeedHQ/runner/pull/77)
- Output information about benches after a local run by @GuillaumeLagrange in [#76](https://github.com/CodSpeedHQ/runner/pull/76)
- Allow specifying oauth token through CLI by @GuillaumeLagrange in [#75](https://github.com/CodSpeedHQ/runner/pull/75)
- Add option to output structured json by @GuillaumeLagrange in [#74](https://github.com/CodSpeedHQ/runner/pull/74)
- Add flags to specify repository from CLI by @GuillaumeLagrange
- Improve error handling for valgrind by @not-matthias in [#67](https://github.com/CodSpeedHQ/runner/pull/67)
- Handle local run failure by @adriencaccia in [#71](https://github.com/CodSpeedHQ/runner/pull/71)

### <!-- 1 -->🐛 Bug Fixes
- Persist logs when running with skip_upload by @GuillaumeLagrange in [#84](https://github.com/CodSpeedHQ/runner/pull/84)
- Valgrind crash for unresolved libpython by @not-matthias in [#82](https://github.com/CodSpeedHQ/runner/pull/82)
- Support trailing slash in origin url by @not-matthias in [#83](https://github.com/CodSpeedHQ/runner/pull/83)
- Use bash to ensure correct behavior across systems by @not-matthias
- Fix test randomly failing due to other test run in parallel by @GuillaumeLagrange
- Check child status code after valgrind by @not-matthias in [#72](https://github.com/CodSpeedHQ/runner/pull/72)

### <!-- 7 -->⚙️ Internals
- Dont use regex in perf map harvest by @not-matthias
- Switch to astral-sh/cargo-dist by @adriencaccia in [#80](https://github.com/CodSpeedHQ/runner/pull/80)


## [3.5.0] - 2025-03-13

### <!-- 0 -->🚀 Features
- Add mode command arg by @adriencaccia in [#69](https://github.com/CodSpeedHQ/runner/pull/69)
- Reduce spacing between groups by @art049
- Improve log messages verbosity and style by @art049
- Add a global setup command to preinstall executors by @art049
- Allow usage on any x86 or arm os with a warning by @GuillaumeLagrange in [#66](https://github.com/CodSpeedHQ/runner/pull/66)

### <!-- 1 -->🐛 Bug Fixes
- Fix valgrind version checks (#65) by @art049 in [#65](https://github.com/CodSpeedHQ/runner/pull/65)

### <!-- 3 -->📚 Documentation
- Add a setup command to the README by @art049 in [#61](https://github.com/CodSpeedHQ/runner/pull/61)


## [3.4.0] - 2025-02-19

### <!-- 0 -->🚀 Features
- Add run_part to upload metadata by @fargito in [#57](https://github.com/CodSpeedHQ/runner/pull/57)

### <!-- 1 -->🐛 Bug Fixes
- Fix stderr error display by @art049 in [#63](https://github.com/CodSpeedHQ/runner/pull/63)

### <!-- 7 -->⚙️ Internals
- Remove useless `get_run_environment_name` method by @fargito
- Rename `platform` to `RunEnvironment` by @fargito
- Add missing spellings by @fargito
- Bump toolchain from 1.79.0 to 1.84.0 by @fargito


## [3.3.1] - 2025-02-13

### <!-- 0 -->🚀 Features
- Bail when performance report s3 upload does not work by @adriencaccia

### <!-- 1 -->🐛 Bug Fixes
- Catch server error as well as client in upload error handling by @adriencaccia in [#64](https://github.com/CodSpeedHQ/runner/pull/64)


## [3.3.0] - 2025-02-12

### <!-- 0 -->🚀 Features
- Allow downgrades while installing valgrind-codspeed by @art049
- Update sysinfo crate by @adriencaccia in [#62](https://github.com/CodSpeedHQ/runner/pull/62)

### <!-- 1 -->🐛 Bug Fixes
- Unify environments between the two modes by @art049 in [#59](https://github.com/CodSpeedHQ/runner/pull/59)

### <!-- 7 -->⚙️ Internals
- Bump valgrind-codspeed version to 3.24.0-0codspeed1 and change supported systems by @art049


## [3.2.2] - 2025-01-14

### <!-- 0 -->🚀 Features
- Add cmd base env to all executors by @adriencaccia in [#56](https://github.com/CodSpeedHQ/runner/pull/56)

### <!-- 1 -->🐛 Bug Fixes
- Support https repo uri not ending with .git by @art049 in [#54](https://github.com/CodSpeedHQ/runner/pull/54)


## [3.2.1] - 2024-11-29

### <!-- 0 -->🚀 Features
- Add support for pipelines triggered through the api by @fargito in [#52](https://github.com/CodSpeedHQ/runner/pull/52)

### <!-- 1 -->🐛 Bug Fixes
- Use correct ref for tag pipelines by @fargito
- Git-cliff configuration for changelog generation by @art049

### <!-- 3 -->📚 Documentation
- Add link to GitLab CI docs by @fargito in [#51](https://github.com/CodSpeedHQ/runner/pull/51)

### <!-- 7 -->⚙️ Internals
- Skip changelog generation for pre-releases by @art049
- Bump pre-commit action by @art049
- Fix changelog markdown template whitespaces by @art049


## [3.2.0] - 2024-11-22

### <!-- 0 -->🚀 Features
- Implement gitlab ci provider by @fargito in [#47](https://github.com/CodSpeedHQ/runner/pull/47)
- Add repository provider to upload metadata by @fargito
- Use system distribution id instead of name by @fargito

### <!-- 2 -->🏗️ Refactor
- Move sender out of ghdata by @fargito
- Rename provider to ci provider by @fargito
- Use string for runId by @fargito
- Improve string interpolation by @fargito

### <!-- 7 -->⚙️ Internals
- Configure git-cliff for changelog generation by @art049
- Add rust settings by @fargito


## [3.1.0] - 2024-11-05

### <!-- 0 -->🚀 Features
- Only pass `PYTHONMALLOC` to the valgrind instrument (#48) by @art049
- Support --version flag by @adriencaccia
- Add cpu and memory data to SystemInfo by @adriencaccia
- Add executor property to UploadMetadata by @adriencaccia
- Add WallTimeExecutor by @adriencaccia
- Support arm64 architecture by @adriencaccia in [#38](https://github.com/CodSpeedHQ/runner/pull/38)

### <!-- 1 -->🐛 Bug Fixes
- Ensure executor logs are not passed to provider logger by @adriencaccia

### <!-- 2 -->🏗️ Refactor
- Use singular for enum InstrumentName by @adriencaccia in [#39](https://github.com/CodSpeedHQ/runner/pull/39)
- Rename introspected_node module into introspected_nodejs to be more specific by @adriencaccia
- Create executor abstraction and add ValgrindExecutor by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Port ubuntu 24 compatibility (#44) by @art049
- Add arm64 Linux musl target by @adriencaccia
- Update cargo-dist to latest version by @adriencaccia


## [3.0.0] - 2024-07-26

### <!-- 0 -->🚀 Features
- Bump rust toolchain by @adriencaccia
- Handle invalid token by @adriencaccia
- Update some logging by @adriencaccia
- Do not display codspeed banner during local run by @adriencaccia
- Disallow empty bench command by @adriencaccia
- Prevent trace valgrind logs to duplicate spinner lines by @adriencaccia
- Update style of terminal output by @adriencaccia
- Change verbs tense to continuous by @adriencaccia
- Add regressions threshold, colors and better style to logs by @adriencaccia
- Style auth link log by @adriencaccia
- Add log groups by @adriencaccia
- Create custom local logger with spinner by @adriencaccia
- Update CLI style by @adriencaccia
- Add system info to upload metadata runner property by @adriencaccia
- Support arm64 arch by @adriencaccia
- Do not install valgrind if correct version is installed by @adriencaccia
- Handle local run by @adriencaccia
- Add local provider by @adriencaccia
- First implementation of auth login command by @adriencaccia

### <!-- 1 -->🐛 Bug Fixes
- Fix malformed valgrind download url by @adriencaccia

### <!-- 2 -->🏗️ Refactor
- Do not create system info inside check_system by @adriencaccia in [#37](https://github.com/CodSpeedHQ/runner/pull/37)
- Move local logger to its own file by @adriencaccia in [#36](https://github.com/CodSpeedHQ/runner/pull/36)
- Move logger group logic to root logger by @adriencaccia
- Rename bin to codspeed by @adriencaccia
- Move runner to run subcommand by @adriencaccia

### <!-- 3 -->📚 Documentation
- Update readme with CLI usage by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Allow some prelude unused imports by @adriencaccia
- Remove useless code in BuildkiteProvider by @adriencaccia
- Remove useless code in GitHubActionsProvide by @adriencaccia
- Remove useless snapshots by @adriencaccia
- Run ci on every pull request by @adriencaccia in [#23](https://github.com/CodSpeedHQ/runner/pull/23)


## [2.4.3] - 2024-07-12

### <!-- 7 -->⚙️ Internals
- Add error chain debug by @adriencaccia in [#34](https://github.com/CodSpeedHQ/runner/pull/34)


## [2.4.2] - 2024-06-14

### <!-- 0 -->🚀 Features
- Better upload endpoint error handling by @adriencaccia in [#29](https://github.com/CodSpeedHQ/runner/pull/29)


## [2.4.1] - 2024-04-29

### <!-- 1 -->🐛 Bug Fixes
- Retrieve root_repository_path from git dir by @adriencaccia in [#20](https://github.com/CodSpeedHQ/runner/pull/20)


## [2.4.0] - 2024-04-26

### <!-- 0 -->🚀 Features
- Use current checked out commit hash in UploadMetadata by @adriencaccia in [#18](https://github.com/CodSpeedHQ/runner/pull/18)


## [2.3.1] - 2024-04-24

### <!-- 1 -->🐛 Bug Fixes
- Properly display stderr and stdout when a setup command fails by @art049 in [#19](https://github.com/CodSpeedHQ/runner/pull/19)


## [2.3.0] - 2024-03-21

### <!-- 0 -->🚀 Features
- Support debian 11 and 12 by @adriencaccia in [#17](https://github.com/CodSpeedHQ/runner/pull/17)

### <!-- 1 -->🐛 Bug Fixes
- Change bump-action job name by @art049


## [2.2.1] - 2024-02-22

### <!-- 0 -->🚀 Features
- Handle symlinks in ignored objects by @art049 in [#16](https://github.com/CodSpeedHQ/runner/pull/16)

### <!-- 7 -->⚙️ Internals
- Add a post anounce bump workflow by @art049 in [#15](https://github.com/CodSpeedHQ/runner/pull/15)


## [2.2.0] - 2024-02-22

### <!-- 0 -->🚀 Features
- Include the execution output in the logs by @art049
- Upload execution logs with the profile by @art049

### <!-- 1 -->🐛 Bug Fixes
- Properly handle log levels with buildkite by @art049 in [#14](https://github.com/CodSpeedHQ/runner/pull/14)

### <!-- 7 -->⚙️ Internals
- Enforce tag signing with cargo release by @art049


## [2.1.1] - 2024-01-30

### <!-- 0 -->🚀 Features
- Send error to error log when logging is enabled by @adriencaccia

### <!-- 1 -->🐛 Bug Fixes
- Use IP address instead of localhost for MongoDB URI by @adriencaccia

### <!-- 2 -->🏗️ Refactor
- Use clap env feature instead of manually checking by @adriencaccia

### <!-- 6 -->🧪 Testing
- Add MongoTracer::try_from tests by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Add codspeed badge by @adriencaccia in [#13](https://github.com/CodSpeedHQ/runner/pull/13)


## [2.1.0] - 2024-01-17

### <!-- 0 -->🚀 Features
- Use instruments list as arg and move instruments inside config by @adriencaccia
- Add debug logging for MongoDB tracer by @adriencaccia
- Allow mongo destination to be dynamically set by @adriencaccia
- Add instruments with mongodb by @adriencaccia

### <!-- 2 -->🏗️ Refactor
- Use shorthand bail by @adriencaccia in [#9](https://github.com/CodSpeedHQ/runner/pull/9)
- Move instruments versions to main by @adriencaccia
- Abstract common upload metadata to trait by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Add comment on dump_log by @adriencaccia


## [2.0.3] - 2024-01-04

### <!-- 1 -->🐛 Bug Fixes
- Bump cargo-dist to remove broken pipe logs by @adriencaccia in [#12](https://github.com/CodSpeedHQ/runner/pull/12)
- Handle error response when retrieving upload data by @adriencaccia in [#11](https://github.com/CodSpeedHQ/runner/pull/11)


## [2.0.2] - 2023-12-04

### <!-- 1 -->🐛 Bug Fixes
- Control cargo-codspeed running environment by @adriencaccia in [#8](https://github.com/CodSpeedHQ/runner/pull/8)

### <!-- 6 -->🧪 Testing
- Add Config::test() factory by @adriencaccia


## [2.0.1] - 2023-12-01

### <!-- 1 -->🐛 Bug Fixes
- Print all lines with the github actions prefix when logging by @adriencaccia in [#7](https://github.com/CodSpeedHQ/runner/pull/7)
- Better handle logging by @adriencaccia


## [2.0.0] - 2023-11-30

### <!-- 0 -->🚀 Features
- Preserve order of struct when serializing in json by @adriencaccia in [#5](https://github.com/CodSpeedHQ/runner/pull/5)
- Handle log level with CODSPEED_LOG variable by @adriencaccia
- Add start_opened_group log macro by @adriencaccia
- Add repositoryRootPath to the upload metadata by @adriencaccia
- Propagate benchmark process error by @adriencaccia
- Change CODSPEED_ENV to generic value by @adriencaccia
- Use sudo if available in setup by @adriencaccia
- Use apt-get instead of apt by @adriencaccia
- Implement builkite provider by @adriencaccia
- Add platform metadata by @adriencaccia
- Use enum for run event instead of strings by @adriencaccia
- Change implem of get_provider to allow different providers by @adriencaccia
- Log everything in GitHub Actions by @adriencaccia in [#4](https://github.com/CodSpeedHQ/runner/pull/4)
- Implement provider specific loggers by @art049
- Switch to musl build target by @art049
- Share REQUEST_CLIENT across crate by @adriencaccia
- Log info and above by default by @adriencaccia
- First implementation by @adriencaccia
- Implement the runner by @art049
- Initial commit by @art049

### <!-- 1 -->🐛 Bug Fixes
- Emove codspeed_introspected_node from PATH to prevent infinite loop by @adriencaccia in [#6](https://github.com/CodSpeedHQ/runner/pull/6)
- Return node script folder instead of file by @adriencaccia
- Use correct tokenless hash log format by @adriencaccia
- Fix fork implementation by @adriencaccia
- Use .tar.gz archive instead of .xz by @adriencaccia
- Use vendored openssl by @art049
- Use correct arg format by @adriencaccia
- Use sudo apt instead of apt by @adriencaccia
- Use corrent node command by @adriencaccia

### <!-- 2 -->🏗️ Refactor
- Make ghData optional by @adriencaccia
- Move ci_provider out of the upload by @art049
- Use async reqwest by @adriencaccia
- Use info instead of println by @adriencaccia

### <!-- 7 -->⚙️ Internals
- Update README.md by @art049
- Remove useless log level default by @adriencaccia
- Update README by @adriencaccia
- Update README by @adriencaccia
- Add some rust settings by @adriencaccia
- Fix skip_setup doc comment by @adriencaccia
- Setup cargo dist by @art049 in [#1](https://github.com/CodSpeedHQ/runner/pull/1)
- Add linting components to the toolchain by @art049


[5.8.3]: https://github.com/CodSpeedHQ/runner/compare/v5.8.2..v5.8.3
[5.8.2]: https://github.com/CodSpeedHQ/runner/compare/v5.8.1..v5.8.2
[5.8.1]: https://github.com/CodSpeedHQ/runner/compare/v5.8.0..v5.8.1
[5.8.0]: https://github.com/CodSpeedHQ/runner/compare/v5.7.0..v5.8.0
[5.7.0]: https://github.com/CodSpeedHQ/runner/compare/v5.6.3..v5.7.0
[5.6.3]: https://github.com/CodSpeedHQ/runner/compare/v5.6.2..v5.6.3
[5.6.2]: https://github.com/CodSpeedHQ/runner/compare/v5.6.1..v5.6.2
[5.6.1]: https://github.com/CodSpeedHQ/runner/compare/v5.6.0..v5.6.1
[5.6.0]: https://github.com/CodSpeedHQ/runner/compare/v5.5.0..v5.6.0
[5.5.0]: https://github.com/CodSpeedHQ/runner/compare/v5.4.2..v5.5.0
[5.4.2]: https://github.com/CodSpeedHQ/runner/compare/v5.4.1..v5.4.2
[5.4.1]: https://github.com/CodSpeedHQ/runner/compare/v5.4.0..v5.4.1
[5.4.0]: https://github.com/CodSpeedHQ/runner/compare/v5.3.1..v5.4.0
[5.3.1]: https://github.com/CodSpeedHQ/runner/compare/v5.3.0..v5.3.1
[5.3.0]: https://github.com/CodSpeedHQ/runner/compare/v5.2.1..v5.3.0
[5.2.1]: https://github.com/CodSpeedHQ/runner/compare/v5.2.0..v5.2.1
[5.2.0]: https://github.com/CodSpeedHQ/runner/compare/v5.1.0..v5.2.0
[5.1.0]: https://github.com/CodSpeedHQ/runner/compare/v5.0.2..v5.1.0
[5.0.2]: https://github.com/CodSpeedHQ/runner/compare/v5.0.1..v5.0.2
[5.0.1]: https://github.com/CodSpeedHQ/runner/compare/v5.0.0..v5.0.1
[5.0.0]: https://github.com/CodSpeedHQ/runner/compare/v4.19.1..v5.0.0
[4.19.1]: https://github.com/CodSpeedHQ/runner/compare/v4.19.0..v4.19.1
[4.19.0]: https://github.com/CodSpeedHQ/runner/compare/v4.18.4..v4.19.0
[4.18.4]: https://github.com/CodSpeedHQ/runner/compare/v4.18.3..v4.18.4
[4.18.3]: https://github.com/CodSpeedHQ/runner/compare/v4.18.2..v4.18.3
[4.18.2]: https://github.com/CodSpeedHQ/runner/compare/v4.18.1..v4.18.2
[4.18.1]: https://github.com/CodSpeedHQ/runner/compare/v4.18.0..v4.18.1
[4.18.0]: https://github.com/CodSpeedHQ/runner/compare/v4.17.6..v4.18.0
[4.17.6]: https://github.com/CodSpeedHQ/runner/compare/v4.17.5..v4.17.6
[4.17.5]: https://github.com/CodSpeedHQ/runner/compare/v4.17.4..v4.17.5
[4.17.4]: https://github.com/CodSpeedHQ/runner/compare/v4.17.3..v4.17.4
[4.17.3]: https://github.com/CodSpeedHQ/runner/compare/v4.17.2..v4.17.3
[4.17.2]: https://github.com/CodSpeedHQ/runner/compare/v4.17.1..v4.17.2
[4.17.1]: https://github.com/CodSpeedHQ/runner/compare/v4.17.0..v4.17.1
[4.17.0]: https://github.com/CodSpeedHQ/runner/compare/v4.16.2..v4.17.0
[4.16.2]: https://github.com/CodSpeedHQ/runner/compare/v4.16.1..v4.16.2
[4.16.1]: https://github.com/CodSpeedHQ/runner/compare/v4.16.0..v4.16.1
[4.16.0]: https://github.com/CodSpeedHQ/runner/compare/v4.15.1..v4.16.0
[4.15.1]: https://github.com/CodSpeedHQ/runner/compare/v4.15.0..v4.15.1
[4.15.0]: https://github.com/CodSpeedHQ/runner/compare/v4.14.0..v4.15.0
[4.14.0]: https://github.com/CodSpeedHQ/runner/compare/v4.13.0..v4.14.0
[4.13.0]: https://github.com/CodSpeedHQ/runner/compare/v4.12.1..v4.13.0
[4.12.1]: https://github.com/CodSpeedHQ/runner/compare/v4.12.0..v4.12.1
[4.12.0]: https://github.com/CodSpeedHQ/runner/compare/v4.11.1..v4.12.0
[4.11.1]: https://github.com/CodSpeedHQ/runner/compare/v4.11.0..v4.11.1
[4.11.0]: https://github.com/CodSpeedHQ/runner/compare/v4.10.6..v4.11.0
[4.10.6]: https://github.com/CodSpeedHQ/runner/compare/v4.10.5..v4.10.6
[4.10.5]: https://github.com/CodSpeedHQ/runner/compare/v4.10.4..v4.10.5
[4.10.4]: https://github.com/CodSpeedHQ/runner/compare/v4.10.3..v4.10.4
[4.10.3]: https://github.com/CodSpeedHQ/runner/compare/v4.10.2..v4.10.3
[4.10.2]: https://github.com/CodSpeedHQ/runner/compare/v4.10.1..v4.10.2
[4.10.1]: https://github.com/CodSpeedHQ/runner/compare/v4.10.0..v4.10.1
[4.10.0]: https://github.com/CodSpeedHQ/runner/compare/v4.9.0..v4.10.0
[4.9.0]: https://github.com/CodSpeedHQ/runner/compare/v4.8.2..v4.9.0
[4.8.2]: https://github.com/CodSpeedHQ/runner/compare/v4.8.1..v4.8.2
[4.8.1]: https://github.com/CodSpeedHQ/runner/compare/v4.8.0..v4.8.1
[4.8.0]: https://github.com/CodSpeedHQ/runner/compare/v4.7.0..v4.8.0
[4.7.0]: https://github.com/CodSpeedHQ/runner/compare/v4.6.0..v4.7.0
[4.6.0]: https://github.com/CodSpeedHQ/runner/compare/v4.5.2..v4.6.0
[4.5.2]: https://github.com/CodSpeedHQ/runner/compare/v4.5.1..v4.5.2
[4.5.1]: https://github.com/CodSpeedHQ/runner/compare/v4.5.0..v4.5.1
[4.5.0]: https://github.com/CodSpeedHQ/runner/compare/v4.4.1..v4.5.0
[4.4.1]: https://github.com/CodSpeedHQ/runner/compare/v4.4.0..v4.4.1
[4.4.0]: https://github.com/CodSpeedHQ/runner/compare/v4.3.4..v4.4.0
[4.3.4]: https://github.com/CodSpeedHQ/runner/compare/v4.3.3..v4.3.4
[4.3.3]: https://github.com/CodSpeedHQ/runner/compare/v4.3.2..v4.3.3
[4.3.2]: https://github.com/CodSpeedHQ/runner/compare/v4.3.1..v4.3.2
[4.3.1]: https://github.com/CodSpeedHQ/runner/compare/v4.3.0..v4.3.1
[4.3.0]: https://github.com/CodSpeedHQ/runner/compare/v4.2.1..v4.3.0
[4.2.1]: https://github.com/CodSpeedHQ/runner/compare/v4.2.0..v4.2.1
[4.2.0]: https://github.com/CodSpeedHQ/runner/compare/v4.1.1..v4.2.0
[4.1.1]: https://github.com/CodSpeedHQ/runner/compare/v4.1.0..v4.1.1
[4.1.0]: https://github.com/CodSpeedHQ/runner/compare/v4.0.1..v4.1.0
[4.0.1]: https://github.com/CodSpeedHQ/runner/compare/v4.0.0..v4.0.1
[4.0.0]: https://github.com/CodSpeedHQ/runner/compare/v3.8.1..v4.0.0
[3.8.1]: https://github.com/CodSpeedHQ/runner/compare/v3.8.0..v3.8.1
[3.8.0]: https://github.com/CodSpeedHQ/runner/compare/v3.7.0..v3.8.0
[3.7.0]: https://github.com/CodSpeedHQ/runner/compare/v3.6.1..v3.7.0
[3.6.1]: https://github.com/CodSpeedHQ/runner/compare/v3.6.0..v3.6.1
[3.6.0]: https://github.com/CodSpeedHQ/runner/compare/v3.5.0..v3.6.0
[3.5.0]: https://github.com/CodSpeedHQ/runner/compare/v3.4.0..v3.5.0
[3.4.0]: https://github.com/CodSpeedHQ/runner/compare/v3.3.1..v3.4.0
[3.3.1]: https://github.com/CodSpeedHQ/runner/compare/v3.3.0..v3.3.1
[3.3.0]: https://github.com/CodSpeedHQ/runner/compare/v3.2.2..v3.3.0
[3.2.2]: https://github.com/CodSpeedHQ/runner/compare/v3.2.1..v3.2.2
[3.2.1]: https://github.com/CodSpeedHQ/runner/compare/v3.2.0..v3.2.1
[3.2.0]: https://github.com/CodSpeedHQ/runner/compare/v3.1.0..v3.2.0
[3.1.0]: https://github.com/CodSpeedHQ/runner/compare/v3.0.0..v3.1.0
[3.0.0]: https://github.com/CodSpeedHQ/runner/compare/v2.4.3..v3.0.0
[2.4.3]: https://github.com/CodSpeedHQ/runner/compare/v2.4.2..v2.4.3
[2.4.2]: https://github.com/CodSpeedHQ/runner/compare/v2.4.1..v2.4.2
[2.4.1]: https://github.com/CodSpeedHQ/runner/compare/v2.4.0..v2.4.1
[2.4.0]: https://github.com/CodSpeedHQ/runner/compare/v2.3.1..v2.4.0
[2.3.1]: https://github.com/CodSpeedHQ/runner/compare/v2.3.0..v2.3.1
[2.3.0]: https://github.com/CodSpeedHQ/runner/compare/v2.2.1..v2.3.0
[2.2.1]: https://github.com/CodSpeedHQ/runner/compare/v2.2.0..v2.2.1
[2.2.0]: https://github.com/CodSpeedHQ/runner/compare/v2.1.1..v2.2.0
[2.1.1]: https://github.com/CodSpeedHQ/runner/compare/v2.1.0..v2.1.1
[2.1.0]: https://github.com/CodSpeedHQ/runner/compare/v2.0.3..v2.1.0
[2.0.3]: https://github.com/CodSpeedHQ/runner/compare/v2.0.2..v2.0.3
[2.0.2]: https://github.com/CodSpeedHQ/runner/compare/v2.0.1..v2.0.2
[2.0.1]: https://github.com/CodSpeedHQ/runner/compare/v2.0.0..v2.0.1

<!-- generated by git-cliff -->
