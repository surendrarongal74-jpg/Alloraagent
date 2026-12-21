//! JS bindings for `packages/core/src/deployment/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// rusty_alloc: faster than the system allocator per call, and batches on all cores do
/// not serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;

pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `isValidImageTag`.
#[napi(js_name = "isValidImageTag")]
pub fn is_valid_image_tag(tag: String) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::is_valid_image_tag(tag)?;
        Ok(out)
    })
}

/// `isValidImageName`.
#[napi(js_name = "isValidImageName")]
pub fn is_valid_image_name(name: String) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::is_valid_image_name(name)?;
        Ok(out)
    })
}

/// `isValidComposeProjectName`.
#[napi(js_name = "isValidComposeProjectName")]
pub fn is_valid_compose_project_name(name: String) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::is_valid_compose_project_name(name)?;
        Ok(out)
    })
}

/// `resolveComposeProjectName`.
#[napi(js_name = "resolveComposeProjectName")]
pub fn resolve_compose_project_name(env: String) -> napi::Result<String> {
    crate::run(move || {
        let env = crate::js::from_json(&env)?;
        let out = port::resolve_compose_project_name(env)?;
        Ok(out)
    })
}

/// `imageRef`.
#[napi(js_name = "imageRef")]
pub fn image_ref(name: String, tag: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::image_ref(name, tag)?;
        Ok(out)
    })
}

/// `forkImageTag`.
#[napi(js_name = "forkImageTag")]
pub fn fork_image_tag(commit: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::fork_image_tag(commit)?;
        Ok(out)
    })
}

/// `isLocalImageTag`.
#[napi(js_name = "isLocalImageTag")]
pub fn is_local_image_tag(tag: String) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::is_local_image_tag(tag)?;
        Ok(out)
    })
}

/// `commitImageTag`.
#[napi(js_name = "commitImageTag")]
pub fn commit_image_tag(commit: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::commit_image_tag(commit)?;
        Ok(out)
    })
}

/// `parseReleaseTag`.
#[napi(js_name = "parseReleaseTag")]
pub fn parse_release_tag(tag: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::parse_release_tag(tag)?;
        crate::js::to_json(&out)
    })
}

/// `compareReleaseTags`.
#[napi(js_name = "compareReleaseTags")]
pub fn compare_release_tags(a: String, b: String) -> napi::Result<f64> {
    crate::run(move || {
        let a = crate::js::from_json(&a)?;
        let b = crate::js::from_json(&b)?;
        let out = port::compare_release_tags(a, b)?;
        Ok(out)
    })
}

/// `parseLsRemoteTags`.
#[napi(js_name = "parseLsRemoteTags")]
pub fn parse_ls_remote_tags(stdout: String) -> napi::Result<Vec<String>> {
    crate::run(move || {
        let out = port::parse_ls_remote_tags(stdout)?;
        Ok(out)
    })
}

/// `parseLsRemoteReleases`.
#[napi(js_name = "parseLsRemoteReleases")]
pub fn parse_ls_remote_releases(stdout: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::parse_ls_remote_releases(stdout)?;
        crate::js::to_json(&out)
    })
}

/// `selectLatestReleaseTag`.
#[napi(js_name = "selectLatestReleaseTag")]
pub fn select_latest_release_tag(tags: Vec<String>) -> napi::Result<Option<String>> {
    crate::run(move || {
        let out = port::select_latest_release_tag(tags)?;
        Ok(out)
    })
}

/// `selectLatestRelease`.
#[napi(js_name = "selectLatestRelease")]
pub fn select_latest_release(releases: String) -> napi::Result<String> {
    crate::run(move || {
        let releases = crate::js::from_json(&releases)?;
        let out = port::select_latest_release(releases)?;
        crate::js::to_json(&out)
    })
}

/// `chooseUpdateStrategy`.
#[napi(js_name = "chooseUpdateStrategy")]
pub fn choose_update_strategy(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::choose_update_strategy(input)?;
        crate::js::to_json(&out)
    })
}

/// `resolveExecutionMode`.
#[napi(js_name = "resolveExecutionMode")]
pub fn resolve_execution_mode(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::resolve_execution_mode(input)?;
        crate::js::to_json(&out)
    })
}

/// `composePullArgv`.
#[napi(js_name = "composePullArgv")]
pub fn compose_pull_argv(target: String, services: String) -> napi::Result<String> {
    crate::run(move || {
        let target = crate::js::from_json(&target)?;
        let services = crate::js::from_json(&services)?;
        let out = port::compose_pull_argv(target, services)?;
        crate::js::to_json(&out)
    })
}

/// `composeUpArgv`.
#[napi(js_name = "composeUpArgv")]
pub fn compose_up_argv(target: String, options: String) -> napi::Result<String> {
    crate::run(move || {
        let target = crate::js::from_json(&target)?;
        let options = crate::js::from_json(&options)?;
        let out = port::compose_up_argv(target, options)?;
        crate::js::to_json(&out)
    })
}

/// `composePsArgv`.
#[napi(js_name = "composePsArgv")]
pub fn compose_ps_argv(target: String) -> napi::Result<String> {
    crate::run(move || {
        let target = crate::js::from_json(&target)?;
        let out = port::compose_ps_argv(target)?;
        crate::js::to_json(&out)
    })
}

/// `gitStatusArgv`.
#[napi(js_name = "gitStatusArgv")]
pub fn git_status_argv() -> napi::Result<Vec<String>> {
    crate::run(move || {
        let out = port::git_status_argv()?;
        Ok(out)
    })
}

/// `gitWorktreeContentDiffArgv`.
#[napi(js_name = "gitWorktreeContentDiffArgv")]
pub fn git_worktree_content_diff_argv() -> napi::Result<Vec<String>> {
    crate::run(move || {
        let out = port::git_worktree_content_diff_argv()?;
        Ok(out)
    })
}

/// `gitIndexContentDiffArgv`.
#[napi(js_name = "gitIndexContentDiffArgv")]
pub fn git_index_content_diff_argv() -> napi::Result<Vec<String>> {
    crate::run(move || {
        let out = port::git_index_content_diff_argv()?;
        Ok(out)
    })
}

/// `gitUntrackedFilesArgv`.
#[napi(js_name = "gitUntrackedFilesArgv")]
pub fn git_untracked_files_argv() -> napi::Result<Vec<String>> {
    crate::run(move || {
        let out = port::git_untracked_files_argv()?;
        Ok(out)
    })
}

/// `parseGitNameOnly`.
#[napi(js_name = "parseGitNameOnly")]
pub fn parse_git_name_only(stdout: String) -> napi::Result<Vec<String>> {
    crate::run(move || {
        let out = port::parse_git_name_only(stdout)?;
        Ok(out)
    })
}

/// `resolveTrackedDirtyPaths`.
#[napi(js_name = "resolveTrackedDirtyPaths")]
pub fn resolve_tracked_dirty_paths(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::resolve_tracked_dirty_paths(input)?;
        crate::js::to_json(&out)
    })
}

/// `composeUpdatePlan`.
#[napi(js_name = "composeUpdatePlan")]
pub fn compose_update_plan(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::compose_update_plan(input)?;
        crate::js::to_json(&out)
    })
}

/// `rollbackTarget`.
#[napi(js_name = "rollbackTarget")]
pub fn rollback_target(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::rollback_target(input)?;
        crate::js::to_json(&out)
    })
}

/// `upsertEnvAssignments`.
#[napi(js_name = "upsertEnvAssignments")]
pub fn upsert_env_assignments(contents: String, assignments: String) -> napi::Result<String> {
    crate::run(move || {
        let assignments = crate::js::from_json(&assignments)?;
        let out = port::upsert_env_assignments(contents, assignments)?;
        Ok(out)
    })
}

/// `validateUpdateRequest`.
#[napi(js_name = "validateUpdateRequest")]
pub fn validate_update_request(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::validate_update_request(input)?;
        crate::js::to_json(&out)
    })
}

/// `parseEnvFlag`.
#[napi(js_name = "parseEnvFlag")]
pub fn parse_env_flag(
    name: String,
    value: Option<String>,
    default_value: bool,
) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::parse_env_flag(name, value, default_value)?;
        Ok(out)
    })
}

/// `normalizeRepoUrl`.
#[napi(js_name = "normalizeRepoUrl")]
pub fn normalize_repo_url(input: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::normalize_repo_url(input)?;
        crate::js::to_json(&out)
    })
}

/// `repoIdentity`.
#[napi(js_name = "repoIdentity")]
pub fn repo_identity(url: String) -> napi::Result<Option<String>> {
    crate::run(move || {
        let out = port::repo_identity(url)?;
        Ok(out)
    })
}

/// `isOfficialRepoUrl`.
#[napi(js_name = "isOfficialRepoUrl")]
pub fn is_official_repo_url(url: String) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::is_official_repo_url(url)?;
        Ok(out)
    })
}

/// `normalizeUpdateBranch`.
#[napi(js_name = "normalizeUpdateBranch")]
pub fn normalize_update_branch(input: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::normalize_update_branch(input)?;
        crate::js::to_json(&out)
    })
}

/// `isGitCommit`.
#[napi(js_name = "isGitCommit")]
pub fn is_git_commit(value: String) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::is_git_commit(value)?;
        Ok(out)
    })
}

/// `parseGitStatusPorcelain`.
#[napi(js_name = "parseGitStatusPorcelain")]
pub fn parse_git_status_porcelain(stdout: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::parse_git_status_porcelain(stdout)?;
        crate::js::to_json(&out)
    })
}

/// `detectRestartSupervisor`.
#[napi(js_name = "detectRestartSupervisor")]
pub fn detect_restart_supervisor(env: String) -> napi::Result<String> {
    crate::run(move || {
        let env = crate::js::from_json(&env)?;
        let out = port::detect_restart_supervisor(env)?;
        crate::js::to_json(&out)
    })
}

/// `restartSupervisorAdvice`.
#[napi(js_name = "restartSupervisorAdvice")]
pub fn restart_supervisor_advice(supervisor: String) -> napi::Result<String> {
    crate::run(move || {
        let supervisor = crate::js::from_json(&supervisor)?;
        let out = port::restart_supervisor_advice(supervisor)?;
        Ok(out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

/// `isValidImageTag` over the binary wire.
#[napi(js_name = "isValidImageTagWire")]
pub fn is_valid_image_tag_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tag: String = r.string16()?;
        let out = &port::is_valid_image_tag(tag)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isValidImageName` over the binary wire.
#[napi(js_name = "isValidImageNameWire")]
pub fn is_valid_image_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let out = &port::is_valid_image_name(name)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isValidComposeProjectName` over the binary wire.
#[napi(js_name = "isValidComposeProjectNameWire")]
pub fn is_valid_compose_project_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let out = &port::is_valid_compose_project_name(name)?;
        w.bool(*out);
        Ok(())
    })
}

static S_RESOLVE_COMPOSE_PROJECT_NAME_0: wire::Schema = wire::Schema::Dyn;

/// `resolveComposeProjectName` over the binary wire.
#[napi(js_name = "resolveComposeProjectNameWire")]
pub fn resolve_compose_project_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let env: serde_json::Value = wire::read_value(r, &S_RESOLVE_COMPOSE_PROJECT_NAME_0)?;
        let out = &port::resolve_compose_project_name(env)?;
        w.string16(out);
        Ok(())
    })
}

/// `imageRef` over the binary wire.
#[napi(js_name = "imageRefWire")]
pub fn image_ref_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let tag: String = r.string16()?;
        let out = &port::image_ref(name, tag)?;
        w.string16(out);
        Ok(())
    })
}

/// `forkImageTag` over the binary wire.
#[napi(js_name = "forkImageTagWire")]
pub fn fork_image_tag_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let commit: String = r.string16()?;
        let out = &port::fork_image_tag(commit)?;
        w.string16(out);
        Ok(())
    })
}

/// `isLocalImageTag` over the binary wire.
#[napi(js_name = "isLocalImageTagWire")]
pub fn is_local_image_tag_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tag: String = r.string16()?;
        let out = &port::is_local_image_tag(tag)?;
        w.bool(*out);
        Ok(())
    })
}

/// `commitImageTag` over the binary wire.
#[napi(js_name = "commitImageTagWire")]
pub fn commit_image_tag_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let commit: String = r.string16()?;
        let out = &port::commit_image_tag(commit)?;
        w.string16(out);
        Ok(())
    })
}

static S_PARSE_RELEASE_TAG_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("tag", wire::Schema::Str16),
    ("major", wire::Schema::Num),
    ("minor", wire::Schema::Num),
    ("patch", wire::Schema::Num),
    ("prerelease", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `parseReleaseTag` over the binary wire.
#[napi(js_name = "parseReleaseTagWire")]
pub fn parse_release_tag_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tag: String = r.string16()?;
        let out = &port::parse_release_tag(tag)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_RELEASE_TAG_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_COMPARE_RELEASE_TAGS_0: wire::Schema = wire::Schema::Dyn;
static S_COMPARE_RELEASE_TAGS_1: wire::Schema = wire::Schema::Dyn;

/// `compareReleaseTags` over the binary wire.
#[napi(js_name = "compareReleaseTagsWire")]
pub fn compare_release_tags_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let a: serde_json::Value = wire::read_value(r, &S_COMPARE_RELEASE_TAGS_0)?;
        let b: serde_json::Value = wire::read_value(r, &S_COMPARE_RELEASE_TAGS_1)?;
        let out = &port::compare_release_tags(a, b)?;
        w.f64(*out);
        Ok(())
    })
}

/// `parseLsRemoteTags` over the binary wire.
#[napi(js_name = "parseLsRemoteTagsWire")]
pub fn parse_ls_remote_tags_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stdout: String = r.string16()?;
        let out = &port::parse_ls_remote_tags(stdout)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

static S_PARSE_LS_REMOTE_RELEASES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("tag", wire::Schema::Str16),
    ("commit", wire::Schema::Str16),
]));

/// `parseLsRemoteReleases` over the binary wire.
#[napi(js_name = "parseLsRemoteReleasesWire")]
pub fn parse_ls_remote_releases_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stdout: String = r.string16()?;
        let out = &port::parse_ls_remote_releases(stdout)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_LS_REMOTE_RELEASES_OUT.inner())?;
        }
        Ok(())
    })
}

/// `selectLatestReleaseTag` over the binary wire.
#[napi(js_name = "selectLatestReleaseTagWire")]
pub fn select_latest_release_tag_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tags: Vec<String> = r.list(|r| r.string16())?;
        let out = &port::select_latest_release_tag(tags)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_SELECT_LATEST_RELEASE_0: wire::Schema = wire::Schema::Dyn;
static S_SELECT_LATEST_RELEASE_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("tag", wire::Schema::Str16),
    ("commit", wire::Schema::Str16),
]));

/// `selectLatestRelease` over the binary wire.
#[napi(js_name = "selectLatestReleaseWire")]
pub fn select_latest_release_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let releases: serde_json::Value = wire::read_value(r, &S_SELECT_LATEST_RELEASE_0)?;
        let out = &port::select_latest_release(releases)?;
        wire::write_value(w, out, &S_SELECT_LATEST_RELEASE_OUT)?;
        Ok(())
    })
}

static S_CHOOSE_UPDATE_STRATEGY_0: wire::Schema = wire::Schema::Dyn;
static S_CHOOSE_UPDATE_STRATEGY_OUT: wire::Schema = wire::Schema::Obj(&[
    ("strategy", wire::Schema::Str16),
    ("reason", wire::Schema::Str16),
]);

/// `chooseUpdateStrategy` over the binary wire.
#[napi(js_name = "chooseUpdateStrategyWire")]
pub fn choose_update_strategy_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_CHOOSE_UPDATE_STRATEGY_0)?;
        let out = &port::choose_update_strategy(input)?;
        wire::write_value(w, out, &S_CHOOSE_UPDATE_STRATEGY_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_EXECUTION_MODE_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_EXECUTION_MODE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("mode", wire::Schema::Str16),
    ("reason", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `resolveExecutionMode` over the binary wire.
#[napi(js_name = "resolveExecutionModeWire")]
pub fn resolve_execution_mode_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_RESOLVE_EXECUTION_MODE_0)?;
        let out = &port::resolve_execution_mode(input)?;
        wire::write_value(w, out, &S_RESOLVE_EXECUTION_MODE_OUT)?;
        Ok(())
    })
}

static S_COMPOSE_PULL_ARGV_0: wire::Schema = wire::Schema::Dyn;
static S_COMPOSE_PULL_ARGV_1: wire::Schema = wire::Schema::Dyn;
static S_COMPOSE_PULL_ARGV_OUT: wire::Schema = wire::Schema::Obj(&[
    ("command", wire::Schema::Str16),
    ("args", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `composePullArgv` over the binary wire.
#[napi(js_name = "composePullArgvWire")]
pub fn compose_pull_argv_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let target: serde_json::Value = wire::read_value(r, &S_COMPOSE_PULL_ARGV_0)?;
        let services: serde_json::Value = wire::read_value(r, &S_COMPOSE_PULL_ARGV_1)?;
        let out = &port::compose_pull_argv(target, services)?;
        wire::write_value(w, out, &S_COMPOSE_PULL_ARGV_OUT)?;
        Ok(())
    })
}

static S_COMPOSE_UP_ARGV_0: wire::Schema = wire::Schema::Dyn;
static S_COMPOSE_UP_ARGV_1: wire::Schema = wire::Schema::Dyn;
static S_COMPOSE_UP_ARGV_OUT: wire::Schema = wire::Schema::Obj(&[
    ("command", wire::Schema::Str16),
    ("args", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `composeUpArgv` over the binary wire.
#[napi(js_name = "composeUpArgvWire")]
pub fn compose_up_argv_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let target: serde_json::Value = wire::read_value(r, &S_COMPOSE_UP_ARGV_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_COMPOSE_UP_ARGV_1)?;
        let out = &port::compose_up_argv(target, options)?;
        wire::write_value(w, out, &S_COMPOSE_UP_ARGV_OUT)?;
        Ok(())
    })
}

static S_COMPOSE_PS_ARGV_0: wire::Schema = wire::Schema::Dyn;
static S_COMPOSE_PS_ARGV_OUT: wire::Schema = wire::Schema::Obj(&[
    ("command", wire::Schema::Str16),
    ("args", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `composePsArgv` over the binary wire.
#[napi(js_name = "composePsArgvWire")]
pub fn compose_ps_argv_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let target: serde_json::Value = wire::read_value(r, &S_COMPOSE_PS_ARGV_0)?;
        let out = &port::compose_ps_argv(target)?;
        wire::write_value(w, out, &S_COMPOSE_PS_ARGV_OUT)?;
        Ok(())
    })
}

/// `gitStatusArgv` over the binary wire.
#[napi(js_name = "gitStatusArgvWire")]
pub fn git_status_argv_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::git_status_argv()?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `gitWorktreeContentDiffArgv` over the binary wire.
#[napi(js_name = "gitWorktreeContentDiffArgvWire")]
pub fn git_worktree_content_diff_argv_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::git_worktree_content_diff_argv()?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `gitIndexContentDiffArgv` over the binary wire.
#[napi(js_name = "gitIndexContentDiffArgvWire")]
pub fn git_index_content_diff_argv_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::git_index_content_diff_argv()?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `gitUntrackedFilesArgv` over the binary wire.
#[napi(js_name = "gitUntrackedFilesArgvWire")]
pub fn git_untracked_files_argv_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::git_untracked_files_argv()?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parseGitNameOnly` over the binary wire.
#[napi(js_name = "parseGitNameOnlyWire")]
pub fn parse_git_name_only_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stdout: String = r.string16()?;
        let out = &port::parse_git_name_only(stdout)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

static S_RESOLVE_TRACKED_DIRTY_PATHS_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_TRACKED_DIRTY_PATHS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("dirty", wire::Schema::Bool),
    ("dirtyPaths", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `resolveTrackedDirtyPaths` over the binary wire.
#[napi(js_name = "resolveTrackedDirtyPathsWire")]
pub fn resolve_tracked_dirty_paths_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_RESOLVE_TRACKED_DIRTY_PATHS_0)?;
        let out = &port::resolve_tracked_dirty_paths(input)?;
        wire::write_value(w, out, &S_RESOLVE_TRACKED_DIRTY_PATHS_OUT)?;
        Ok(())
    })
}

static S_COMPOSE_UPDATE_PLAN_0: wire::Schema = wire::Schema::Dyn;
static S_COMPOSE_UPDATE_PLAN_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("label", wire::Schema::Str16),
    ("command", wire::Schema::Str16),
    ("args", wire::Schema::List(&wire::Schema::Str16)),
]));

/// `composeUpdatePlan` over the binary wire.
#[napi(js_name = "composeUpdatePlanWire")]
pub fn compose_update_plan_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_COMPOSE_UPDATE_PLAN_0)?;
        let out = &port::compose_update_plan(input)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_COMPOSE_UPDATE_PLAN_OUT.inner())?;
        }
        Ok(())
    })
}

static S_ROLLBACK_TARGET_0: wire::Schema = wire::Schema::Dyn;
static S_ROLLBACK_TARGET_OUT: wire::Schema = wire::Schema::Dyn;

/// `rollbackTarget` over the binary wire.
#[napi(js_name = "rollbackTargetWire")]
pub fn rollback_target_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_ROLLBACK_TARGET_0)?;
        let out = &port::rollback_target(input)?;
        wire::write_value(w, out, &S_ROLLBACK_TARGET_OUT)?;
        Ok(())
    })
}

static S_UPSERT_ENV_ASSIGNMENTS_1: wire::Schema = wire::Schema::Dyn;

/// `upsertEnvAssignments` over the binary wire.
#[napi(js_name = "upsertEnvAssignmentsWire")]
pub fn upsert_env_assignments_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let contents: String = r.string16()?;
        let assignments: serde_json::Value = wire::read_value(r, &S_UPSERT_ENV_ASSIGNMENTS_1)?;
        let out = &port::upsert_env_assignments(contents, assignments)?;
        w.string16(out);
        Ok(())
    })
}

static S_VALIDATE_UPDATE_REQUEST_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_UPDATE_REQUEST_OUT: wire::Schema = wire::Schema::Dyn;

/// `validateUpdateRequest` over the binary wire.
#[napi(js_name = "validateUpdateRequestWire")]
pub fn validate_update_request_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_VALIDATE_UPDATE_REQUEST_0)?;
        let out = &port::validate_update_request(input)?;
        wire::write_value(w, out, &S_VALIDATE_UPDATE_REQUEST_OUT)?;
        Ok(())
    })
}

/// `parseEnvFlag` over the binary wire.
#[napi(js_name = "parseEnvFlagWire")]
pub fn parse_env_flag_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let value: Option<String> = r.opt_js(|r| r.string16())?;
        let default_value: bool = r.bool()?;
        let out = &port::parse_env_flag(name, value, default_value)?;
        w.bool(*out);
        Ok(())
    })
}

static S_NORMALIZE_REPO_URL_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeRepoUrl` over the binary wire.
#[napi(js_name = "normalizeRepoUrlWire")]
pub fn normalize_repo_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: String = r.string16()?;
        let out = &port::normalize_repo_url(input)?;
        wire::write_value(w, out, &S_NORMALIZE_REPO_URL_OUT)?;
        Ok(())
    })
}

/// `repoIdentity` over the binary wire.
#[napi(js_name = "repoIdentityWire")]
pub fn repo_identity_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let out = &port::repo_identity(url)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

/// `isOfficialRepoUrl` over the binary wire.
#[napi(js_name = "isOfficialRepoUrlWire")]
pub fn is_official_repo_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let out = &port::is_official_repo_url(url)?;
        w.bool(*out);
        Ok(())
    })
}

static S_NORMALIZE_UPDATE_BRANCH_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeUpdateBranch` over the binary wire.
#[napi(js_name = "normalizeUpdateBranchWire")]
pub fn normalize_update_branch_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: String = r.string16()?;
        let out = &port::normalize_update_branch(input)?;
        wire::write_value(w, out, &S_NORMALIZE_UPDATE_BRANCH_OUT)?;
        Ok(())
    })
}

/// `isGitCommit` over the binary wire.
#[napi(js_name = "isGitCommitWire")]
pub fn is_git_commit_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: String = r.string16()?;
        let out = &port::is_git_commit(value)?;
        w.bool(*out);
        Ok(())
    })
}

static S_PARSE_GIT_STATUS_PORCELAIN_OUT: wire::Schema = wire::Schema::Obj(&[
    ("clean", wire::Schema::Bool),
    ("changed", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `parseGitStatusPorcelain` over the binary wire.
#[napi(js_name = "parseGitStatusPorcelainWire")]
pub fn parse_git_status_porcelain_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stdout: String = r.string16()?;
        let out = &port::parse_git_status_porcelain(stdout)?;
        wire::write_value(w, out, &S_PARSE_GIT_STATUS_PORCELAIN_OUT)?;
        Ok(())
    })
}

static S_DETECT_RESTART_SUPERVISOR_0: wire::Schema = wire::Schema::Dyn;
static S_DETECT_RESTART_SUPERVISOR_OUT: wire::Schema = wire::Schema::Dyn;

/// `detectRestartSupervisor` over the binary wire.
#[napi(js_name = "detectRestartSupervisorWire")]
pub fn detect_restart_supervisor_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let env: serde_json::Value = wire::read_value(r, &S_DETECT_RESTART_SUPERVISOR_0)?;
        let out = &port::detect_restart_supervisor(env)?;
        wire::write_value(w, out, &S_DETECT_RESTART_SUPERVISOR_OUT)?;
        Ok(())
    })
}

static S_RESTART_SUPERVISOR_ADVICE_0: wire::Schema = wire::Schema::Dyn;

/// `restartSupervisorAdvice` over the binary wire.
#[napi(js_name = "restartSupervisorAdviceWire")]
pub fn restart_supervisor_advice_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let supervisor: serde_json::Value = wire::read_value(r, &S_RESTART_SUPERVISOR_ADVICE_0)?;
        let out = &port::restart_supervisor_advice(supervisor)?;
        w.string16(out);
        Ok(())
    })
}
