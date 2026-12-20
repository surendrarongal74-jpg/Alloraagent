# Rust migration plan: allora-agent-v2 (TypeScript/JavaScript)

25 packages, 2377 source files (499059 lines), 2359 test files, 677 UI files, grouped into 377 units.

> **Warning:** this machine runs Node v22.23.5 and package.json `engines.node` asks for `^24.15.0 || >=26.0.0`: `npm ci` may refuse it, and `record`, `diff`, `gate` and `bench` would run the original under another Node than the project's. Switch Node (`nvm use`, `mise use`) before recording

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 166 | 130 | 3 | 78 |

> 2 files had parse errors: units that hold one have partial results, and are marked caution unless they were already blocked or kept.

## Start here

Check runtime dependencies and side effects before porting. Priority combines readiness, loops, tests and size. Test counts show direct runtime imports.

| # | Unit | Status | Next step | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `packages/contracts/src/text/` | ready | record | 87 | 71 | 79 | 3 | wasm-bindgen | String offsets and slicing (7); Regex features the `regex` crate lacks (5); URL and encoding APIs (1) |
| 2 | `packages/auth/src/passkey.ts` | ready | record | 38 | 70 | 100 | 1 | napi-rs | URL and encoding APIs (2); Insertion-ordered maps and object keys (1); Exceptions (1) |
| 3 | `packages/core/src/locale/` | ready | record | 144 | 70 | 87 | 5 | napi-rs | Intl and locale-aware strings (3); Async and promises (2); Callback-shaped APIs (2) |
| 4 | `packages/logging/src/context.ts` | ready | record | 18 | 67 | 100 | 2 | napi-rs | Callback-shaped APIs (1) |
| 5 | `packages/chat-ui/src/mermaid.ts` | ready | record | 123 | 64 | 78 | 3 | napi-rs | Regex features the `regex` crate lacks (8); String offsets and slicing (3) |
| 6 | `packages/contracts/src/personal-calendar/` | ready | record | 165 | 58 | 80 | 0 | wasm-bindgen | Date parsing (4); Intl and locale-aware strings (1); Dynamic typing (1) |
| 7 | `packages/logging/src/redaction.ts` | ready | record | 254 | 58 | 62 | 2 | napi-rs | Regexes built at runtime (13); Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 8 | `packages/logging/src/ids.ts` | ready | record | 35 | 56 | 89 | 0 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 9 | `packages/core/src/deployment/` | ready | record | 602 | 51 | 54 | 3 | napi-rs | String offsets and slicing (8); Regex features the `regex` crate lacks (4); Insertion-ordered maps and object keys (6) |
| 10 | `packages/logging/src/bounded-event.ts` | ready | record | 74 | 80 | 95 | 1 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (2); Callback-shaped APIs (1) |

### `packages/contracts/src/text/`

87 lines in 3 files, full import wave 0, priority 71, readiness 79, bridge **wasm-bindgen**.

- Leaf: imports no other unit.
- 3 test files import it directly.
- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- String offsets and slicing x7: `packages/contracts/src/text/link-label.ts:54`, `packages/contracts/src/text/link-label.ts:55`, `packages/contracts/src/text/link-label.ts:57`
- Regex features the `regex` crate lacks x5: `packages/contracts/src/text/link-label.ts:30`, `packages/contracts/src/text/markdown-text.ts:9`, `packages/contracts/src/text/markdown-text.ts:10`
- URL and encoding APIs x1: `packages/contracts/src/text/link-label.ts:12`
- Exceptions x2: `packages/contracts/src/text/link-label.ts:11`, `packages/contracts/src/text/link-label.ts:20`
- Number semantics x1: `packages/contracts/src/text/markdown-text.ts:37`

### `packages/auth/src/passkey.ts`

38 lines in 1 file, full import wave 0, priority 70, readiness 100, bridge **napi-rs**.

- androidApkKeyHashOrigin: `fingerprint` is decoded inside (Buffer.from(hex, "hex"), packages/auth/src/passkey.ts:47): generated strings may miss cases that depend on the decoded content. Record real payloads with `--inputs`.
- Leaf: imports no other unit.
- 1 test file imports it directly.
- URL and encoding APIs x2: `packages/auth/src/passkey.ts:21`, `packages/auth/src/passkey.ts:29`
- Insertion-ordered maps and object keys x1: `packages/auth/src/passkey.ts:48`
- Exceptions x1: `packages/auth/src/passkey.ts:20`

### `packages/core/src/locale/`

144 lines in 4 files, full import wave 4, priority 70, readiness 87, bridge **napi-rs**.

- Share types from `packages/contracts/src/index.ts`, `@rakazo/contracts` without loading those units at runtime.
- 5 test files import it directly.
- Intl and locale-aware strings x3: `packages/core/src/locale/device-timezone.ts:3`, `packages/core/src/locale/device-timezone.ts:9`, `packages/core/src/locale/device-timezone.ts:27`
- Async and promises x2: `packages/core/src/locale/ui-locale.ts:80`, `packages/core/src/locale/ui-locale.ts:87`
- Callback-shaped APIs x2: `packages/core/src/locale/ui-locale.ts:81`, `packages/core/src/locale/ui-locale.ts:82`
- Exceptions x2: `packages/core/src/locale/device-timezone.ts:8`, `packages/core/src/locale/device-timezone.ts:26`

### `packages/logging/src/context.ts`

18 lines in 1 file, full import wave 1, priority 67, readiness 100, bridge **napi-rs**.

- Share types from `packages/logging/src/types.ts` without loading those units at runtime.
- 2 test files import it directly.
- Callback-shaped APIs x1: `packages/logging/src/context.ts:15`

### `packages/chat-ui/src/mermaid.ts`

123 lines in 1 file, full import wave 1, priority 64, readiness 78, bridge **napi-rs**.

- Share types from `packages/ui-tokens/src/index.ts`, `@rakazo/ui-tokens` without loading those units at runtime.
- 3 test files import it directly.
- Regex features the `regex` crate lacks x8: `packages/chat-ui/src/mermaid.ts:5`, `packages/chat-ui/src/mermaid.ts:24`, `packages/chat-ui/src/mermaid.ts:27`
- String offsets and slicing x3: `packages/chat-ui/src/mermaid.ts:24`, `packages/chat-ui/src/mermaid.ts:27`, `packages/chat-ui/src/mermaid.ts:38`

## Public API

What each package exports from its entry files. Within comparable runtime stages, Start here favors units that expose a bridgeable public API.

- `@rakazo/adapter-kit`: 87 public exports; 19 can cross the bridge as declared: `cloudAgentPollJobKey`, `computerControlExpireJobKey`, `computerSleepJobKey`, `connectionCleanupJobKey`, `historyCompactJobKey`, `isModelCredentialRejected`, `isProviderTimeout`, `isRetryableProviderUnavailable` and 11 more; 68 cannot: `AdapterRegistry` (`register`: uses `T`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `BillingCheckoutCompletedError` (extends another class, public field `code`), `BillingCustomerNotFoundError` (extends another class, public field `code`) and 65 more.
- `@rakazo/adapters`: 1098 public exports; 289 can cross the bridge as declared: `absoluteHttpOrigin`, `advanceUnchangedVisualGuard`, `allowlistDrift`, `apnsVoipConfig`, `applyMcpSourcePreset`, `applyPlaceholderAction`, `approvedModelCreditOffering`, `asConnectorTools` and 281 more; 809 cannot: `AwsKmsKeyProvider` (async or generator method `wrap`, async or generator method `unwrap`), `BillingEmulator` (public field `price`, public field `modelCredits`, public field `creditCheckouts`, public field `byokCheckouts`, public field `creditPurchases`, public field `customers`, public field `checkouts`, public field `subscriptions`, public field `balanceCredits`, async or generator method `getPrice`, async or generator method `createCustomer`, async or generator method `createCheckout`, async or generator method `createCreditCheckout`, async or generator method `createByokCheckout`, async or generator method `endTrial`, async or generator method `changeByokPlan`, async or generator method `endByokPlans`, async or generator method `grantBalanceCredit`, async or generator method `listCreditPurchases`, async or generator method `setMonthlyCredits`, async or generator method `createPortal`, async or generator method `getCustomerSubscription`, async or generator method `updateSeats`, async or generator method `cancelCustomerSubscriptions`, async or generator method `expireCheckout`, async or generator method `expireOpenCheckouts`, async or generator method `customerForPayment`), `BrowserStillRunningError` (extends another class) and 806 more.
- `@rakazo/api`: 4 public exports; 3 can cross the bridge as declared: `browserMeetingMediaEmulator`, `createMeetingMediaEmulator`, `meetingTone`; 1 cannot: `createApp` (takes or returns a function).
- `@rakazo/auth`: 29 public exports; 20 can cross the bridge as declared: `agentImportEmail`, `buildTrustedOrigins`, `homeDeletionEmail`, `integrationClaimConfirmEmail`, `isBlockedAuthPath`, `modelConnectionEmail`, `oidcAuthorizationParams`, `organizationInvitationEmail` and 12 more; 9 cannot: `authRateLimitOptions` (reads the environment (`process.env`): the recording would hold this machine's value), `createAuth` (checks `instanceof`: class identity does not survive the bridge), `createDirectory` (takes or returns a function) and 6 more.
- `@rakazo/chat-ui`: 21 public exports; 9 can cross the bridge as declared: `chatMermaidConfig`, `isMermaidFence`, `markdownCodeBlocks`, `mermaidSvgImage`, `pageStateRetryable`, `plainTextLinkParts`, `useNativeLinkConfirm`, `useNow` and 1 more; 12 cannot: `LinkifiedText` (takes or returns a function), `MarkdownCopyProvider` (takes or returns a function), `MarkdownLinkPromptProvider` (takes or returns a function) and 9 more.
- `@rakazo/contracts`: 217 public exports; 133 can cross the bridge as declared: `alloraSiteUrl`, `allowedModelHeaderName`, `appContentSecurityPolicy`, `artifactPreviewKind`, `attachmentMaxBytes`, `attachmentMaxCount`, `attachmentSizeLabel`, `authenticatorKey` and 125 more; 84 cannot: `ConnectionSetupError` (extends another class), `agentImportErrorReason` (uses `AGENT_IMPORT_ERROR_REASONS`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `applySavedCloudComputerSize` (uses `CloudComputersSchema`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object) and 81 more.
- `@rakazo/core`: 951 public exports; 619 can cross the bridge as declared: `SpokenMemory`, `accountDisplay`, `addScreenProxyCapability`, `agentImportFolder`, `agentImportLeftoverMessages`, `agentImportSkillFiles`, `ambientValue`, `analyticsScreen` and 611 more; 332 cannot: `AgentImportArchiveError` (extends another class, public parameter properties), `AiConsentBlocked` (extends another class), `AttachmentValidationError` (extends another class) and 329 more.
- `@rakazo/db`: 477 public exports; 76 can cross the bridge as declared: `accountPreferencesChangesScope`, `activeFreeByokTier`, `artifactKeyId`, `availableInSpace`, `botProfileLabelsChanged`, `byokFreeUntil`, `chatAlertTopic`, `chooseModelCredential` and 68 more; 401 cannot: `AccountBeingDeletedError` (extends another class), `AlreadyOrganizationMemberError` (extends another class), `AnswerTooLongError` (extends another class) and 398 more.
- `@rakazo/i18n`: 53 public exports; 34 can cross the bridge as declared: `authErrorText`, `botRemovalWarning`, `computerName`, `computerPreviewPlaceholder`, `computerUsageDetails`, `credentialIssueText`, `cronLabels`, `cronUnitLabel` and 26 more; 19 cannot: `activityPreview` (uses `RunActivityRowSchema`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `billingDateLabel` (uses `BillingStatusSchema`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `computerLabel` (uses `ComputerModeSchema`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object) and 16 more.
- `@rakazo/logging`: 50 public exports; 26 can cross the bridge as declared: `correlationBindings`, `createClientErrorReporter`, `createJobCorrelation`, `establishRequestCorrelation`, `formatTraceparent`, `generateRequestId`, `generateSpanId`, `generateTraceId` and 18 more; 24 cannot: `bestEffort` (uses `PromiseLike`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `clientCorrelationHeaders` (takes or returns a function), `createAxiomSinkFromEnv` (reads the environment (`process.env`): the recording would hold this machine's value) and 21 more.
- `@rakazo/memory`: 1 public export; 1 cannot: `MarkdownMemoryStore` (async or generator method `read`, async or generator method `search`, async or generator method `commit`, async or generator method `remove`, async or generator method `exportMarkdown`, async or generator method `importMarkdown`).
- `@rakazo/page-kit`: 5 public exports; 4 can cross the bridge as declared: `buildPageRuntime`, `checkPageSource`, `compilePageSource`, `declaredSources`; 1 cannot: `pageViewerCode` (checks `instanceof`: class identity does not survive the bridge).
- `@rakazo/sandbox-supervisor`: 42 public exports; 26 can cross the bridge as declared: `computerBridgeNameFor`, `computerBrowserProxyPacMatches`, `computerDnsMatches`, `computerNetworkCreateOptions`, `computerNetworkNameFor`, `computerNetworkNamesForCleanup`, `computerPortBindings`, `computerResourceLimits` and 18 more; 16 cannot: `assertComputerMountSources` (returns nothing: the recording only compares return values, so a port that does nothing would pass), `assertVolumeSubpathSupport` (returns nothing: the recording only compares return values, so a port that does nothing would pass), `computerComputeGpusMatch` (uses `Docker`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object) and 13 more.
- `@rakazo/testkit`: 3 public exports; 3 cannot: `DestinationEmulator` (public field `records`, async or generator method `discoverTools`, async or generator method `execute`), `McpEmulator` (public field `port`, public field `writes`, async or generator method `start`, async or generator method `stop`), `sessionCookieHeader` (uses `Response`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object).
- `@rakazo/ui-tokens`: 14 public exports; 7 can cross the bridge as declared: `activeAppFontFamily`, `appFontStyle`, `cssVariableName`, `googleFontStylesheetUrl`, `renderTokensCss`, `tokensForAppearance`, `webTokensForAppearance`; 7 cannot: `appFont` (uses `APP_FONTS`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `isAppearancePreference` (uses `APPEARANCE_PREFERENCES`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `normalizeAppearancePreference` (uses `APPEARANCE_PREFERENCES`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object) and 4 more.
- `@rakazo/ui-web`: 210 public exports; 9 can cross the bridge as declared: `AppMarkStack`, `Wordmark`, `defaultBotAvatarValue`, `parseBotAvatar`, `resolvePersonaColorDef`, `useAvatarMotionVisibility`, `useIsMobile`, `useKitLabels` and 1 more; 201 cannot: `AlertDialog` (uses `AlertDialogPrimitive`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `AlertDialogAction` (uses `React`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `AlertDialogCancel` (uses `AlertDialogPrimitive`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object) and 198 more.
- `@rakazo/updater`: 5 public exports; 1 can cross the bridge as declared: `restoreCheckoutArgv`; 4 cannot: `applyStableUpdate` (uses `ReturnType`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `commandEnvironment` (uses `NodeJS`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object), `createUpdaterApp` (takes or returns a function) and 1 more.

## Why these picks, and what is left to decide

- `packages/contracts/src/text/`: Pick 1 of 10: priority 71, readiness 79, 87 lines, status ready. Runtime wave 0. Defines 5 public exports of `@rakazo/contracts` that can cross the bridge. Trace a public call such as `decodeHtmlEntities`. Record representative inputs and expected outputs before porting.
  - Within 1 priority points of `packages/auth/src/passkey.ts`: the scores do not tell them apart. Ask which the user needs first.
  - 1 of 6 exports cannot cross the bridge as declared: `bridge` keeps it in the original and says why.
  - Look at `packages/contracts/src/text/markdown-text.ts:24`, `packages/contracts/src/text/link-label.ts:54`, `packages/contracts/src/text/link-label.ts:55`, `packages/contracts/src/text/link-label.ts:57`, `packages/contracts/src/text/link-label.ts:30`.
- `packages/auth/src/passkey.ts`: Pick 2 of 10: priority 70, readiness 100, 38 lines, status ready. Runtime wave 0. Defines 1 public export of `@rakazo/auth` that can cross the bridge. Trace a public call such as `passkeyRelyingParty`. Record representative inputs and expected outputs before porting.
  - Ties with `packages/core/src/locale/` on priority; it comes first by its higher readiness. If the user needs `packages/core/src/locale/` sooner, take that one first.
  - Look at `packages/auth/src/passkey.ts:15`.
- `packages/core/src/locale/`: Pick 3 of 10: priority 70, readiness 87, 144 lines, status ready. Runtime wave 0. Defines 8 public exports of `@rakazo/core` that can cross the bridge. Trace a public call such as `deviceTimezoneStep`. Record representative inputs and expected outputs before porting.
  - 1 of 9 exports cannot cross the bridge as declared: `bridge` keeps it in the original and says why.
  - Look at `packages/core/src/locale/device-timezone.ts:49`, `packages/core/src/locale/device-timezone.ts:3`, `packages/core/src/locale/device-timezone.ts:9`, `packages/core/src/locale/device-timezone.ts:27`.
- `packages/logging/src/context.ts`: Pick 4 of 10: priority 67, readiness 100, 18 lines, status ready. Runtime wave 0. Defines 1 public export of `@rakazo/logging` that can cross the bridge. Trace a public call such as `getLogContext`. Record representative inputs and expected outputs before porting.
  - 2 of 3 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `packages/logging/src/context.ts:11`.
- `packages/chat-ui/src/mermaid.ts`: Pick 5 of 10: priority 64, readiness 78, 123 lines, status ready. Runtime wave 0. Defines 3 public exports of `@rakazo/chat-ui` that can cross the bridge. Trace a public call such as `chatMermaidConfig`. Record representative inputs and expected outputs before porting.
  - Look at `packages/chat-ui/src/mermaid.ts:79`, `packages/chat-ui/src/mermaid.ts:5`, `packages/chat-ui/src/mermaid.ts:24`, `packages/chat-ui/src/mermaid.ts:27`, `packages/chat-ui/src/mermaid.ts:38`.
- `packages/contracts/src/personal-calendar/`: Pick 6 of 10: priority 58, readiness 80, 165 lines, status ready. Runtime wave 0. Defines 1 public export of `@rakazo/contracts` that can cross the bridge. Trace a public call such as `calendarOperationSource`. Record representative inputs and expected outputs before porting.
  - Ties with `packages/logging/src/redaction.ts` on priority; it comes first by its higher readiness. If the user needs `packages/logging/src/redaction.ts` sooner, take that one first.
  - Look at `packages/contracts/src/personal-calendar/personal-calendar.ts:165`, `packages/contracts/src/personal-calendar/personal-calendar.ts:34`, `packages/contracts/src/personal-calendar/personal-calendar.ts:44`, `packages/contracts/src/personal-calendar/personal-calendar.ts:13`.
- `packages/logging/src/redaction.ts`: Pick 7 of 10: priority 58, readiness 62, 254 lines, status ready. Runtime wave 0. Defines 2 public exports of `@rakazo/logging` that can cross the bridge. Trace a public call such as `redactBindings`. Record representative inputs and expected outputs before porting.
  - Within 2 priority points of `packages/logging/src/ids.ts`: the scores do not tell them apart. Ask which the user needs first.
  - Look at `packages/logging/src/redaction.ts:73`, `packages/logging/src/redaction.ts:36`, `packages/logging/src/redaction.ts:37`, `packages/logging/src/redaction.ts:85`, `packages/logging/src/redaction.ts:201`.
- `packages/logging/src/ids.ts`: Pick 8 of 10: priority 56, readiness 89, 35 lines, status ready. Runtime wave 0. Defines 6 public exports of `@rakazo/logging` that can cross the bridge. Trace a public call such as `formatTraceparent`. Record representative inputs and expected outputs before porting.
  - Look at `packages/logging/src/ids.ts:41`, `packages/logging/src/ids.ts:32`, `packages/logging/src/ids.ts:3`.
- `packages/core/src/deployment/`: Pick 9 of 10: priority 51, readiness 54, 602 lines, status ready. Runtime wave 0. Defines 38 public exports of `@rakazo/core` that can cross the bridge. Trace a public call such as `chooseUpdateStrategy`. Record representative inputs and expected outputs before porting.
  - Look at `packages/core/src/deployment/compose-update.ts:235`, `packages/core/src/deployment/compose-update.ts:66`, `packages/core/src/deployment/compose-update.ts:137`, `packages/core/src/deployment/compose-update.ts:163`, `packages/core/src/deployment/compose-update.ts:52`.
- `packages/logging/src/bounded-event.ts`: Pick 10 of 10: priority 80, readiness 95, 74 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Look at `packages/logging/src/bounded-event.ts:59`.
- `apps/api/src/account/`: Defer this unit until the checks below are resolved. Runtime wave 18. The import cycle includes `apps/api/src/auth/`, `apps/api/src/bot-access/`, `apps/api/src/bots/`, `apps/api/src/calls/` and 14 more. Check `apps/api/src/client-error-status.ts`, `apps/api/src/messaging/intake/`, `apps/api/src/routines/`, `apps/api/src/rpc-errors.ts` and 17 more first.
  - Runtime dependency `packages/core/src/asks/`. `wallClock` is defined twice. Rename one export. If they are in separate files, you can bridge a file alone.
  - Runtime dependency `packages/auth/src/agent-import-email.tsx`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `packages/db/src/index.ts`. Resolve the missing imports and check the dependency order again.
  - Trace one entry through the cycle and test that boundary before splitting it.
  - Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Runtime dependency `packages/core/src/asks/`. Compare arguments after each call as well as the return value.
  - No Rust crate is known for `@hono/node-server`, `@modelcontextprotocol/sdk`, `@orpc/server`, `fflate`, `mermaid`, `vitest`: find one, or port them first.
  - 376 of 453 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `packages/core/src/primitives/time-zones.test-support.ts:134`, `packages/core/src/primitives/time.ts:70`, `packages/db/src/index.ts`, `apps/api/src/account/free-model-usage.ts:9`, `apps/api/src/account/account-deletion.ts:228`.
- `apps/api/src/billing/`: Defer this unit until the checks below are resolved. Runtime wave 19. Check `apps/api/src/account/`, `packages/adapter-kit/src/index.ts`, `packages/adapters/src/index.ts`, `packages/contracts/src/index.ts` and 4 more first.
  - Runtime dependency `packages/core/src/asks/`. `wallClock` is defined twice. Rename one export. If they are in separate files, you can bridge a file alone.
  - Runtime dependency `packages/auth/src/agent-import-email.tsx`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `packages/db/src/index.ts`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `apps/api/src/account/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `apps/api/src/account/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Runtime dependency `packages/core/src/asks/`. Compare arguments after each call as well as the return value.
  - No Rust crate is known for `@orpc/server`: find one, or port it first.
  - 16 of 19 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `packages/core/src/primitives/time-zones.test-support.ts:134`, `packages/core/src/primitives/time.ts:70`, `packages/db/src/index.ts`, `apps/api/src/account/free-model-usage.ts:9`, `apps/api/src/billing/billing.ts:184`.
- `apps/api/src/cli/admin/`: Defer this unit until the checks below are resolved. Runtime wave 20. Check `apps/api/src/account/`, `apps/api/src/billing/`, `packages/adapters/src/index.ts`, `packages/contracts/src/index.ts` and 3 more first.
  - Runtime dependency `packages/adapters/src/approvals/`. `asRecord` is defined twice. Rename one export. If they are in separate files, you can bridge a file alone.
  - Runtime dependency `packages/auth/src/agent-import-email.tsx`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `packages/db/src/index.ts`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `apps/api/src/account/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `apps/api/src/account/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Runtime dependency `packages/adapters/src/approvals/`. Compare arguments after each call as well as the return value.
  - 6 of 8 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `packages/adapters/src/integrations/connector-http.ts:130`, `packages/adapters/src/messaging/messaging-platform-descriptor.ts:67`, `packages/db/src/index.ts`, `apps/api/src/cli/admin/account-delete.ts:120`, `apps/api/src/cli/admin/billing-commands.ts:304`.
- `apps/api/src/env.ts`: Defer this unit until the checks below are resolved. Runtime wave 20. Check `apps/api/src/billing/`, `apps/api/src/voice/`, `packages/adapters/src/index.ts`, `packages/auth/src/index.ts` and 5 more first.
  - Runtime dependency `packages/adapters/src/approvals/`. `asRecord` is defined twice. Rename one export. If they are in separate files, you can bridge a file alone.
  - Runtime dependency `packages/auth/src/agent-import-email.tsx`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `packages/adapters/src/approvals/`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `apps/api/src/billing/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `packages/contracts/src/account/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Check for shared state on this path. Compare repeated calls and a fresh run.
  - Runtime dependency `apps/api/src/billing/`. Check for time or randomness on this path. Pin those inputs before recording.
  - Runtime dependency `packages/adapters/src/approvals/`. Compare arguments after each call as well as the return value.
  - 2 of 3 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `packages/adapters/src/integrations/connector-http.ts:130`, `packages/adapters/src/messaging/messaging-platform-descriptor.ts:67`, `packages/adapters/src/secrets/secret-cleanup.ts`, `apps/api/src/env.ts:202`, `apps/api/src/billing/billing.ts:184`.
- `apps/api/src/meetings/media/`: Defer this unit until the checks below are resolved. Runtime wave 19. Check `apps/api/src/account/`, `apps/api/src/voice/`, `packages/adapter-kit/src/index.ts`, `packages/adapters/src/approvals/` and 6 more first.
  - Runtime dependency `packages/adapters/src/approvals/`. `asRecord` is defined twice. Rename one export. If they are in separate files, you can bridge a file alone.
  - Runtime dependency `packages/auth/src/agent-import-email.tsx`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `packages/adapters/src/approvals/`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `apps/api/src/account/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `apps/api/src/account/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Runtime dependency `packages/adapters/src/approvals/`. Compare arguments after each call as well as the return value.
  - No Rust crate is known for `@hono/node-server`: find one, or port it first.
  - 4 of 10 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `packages/adapters/src/integrations/connector-http.ts:130`, `packages/adapters/src/messaging/messaging-platform-descriptor.ts:67`, `packages/adapters/src/secrets/secret-cleanup.ts`, `apps/api/src/account/free-model-usage.ts:9`, `apps/api/src/meetings/media/app-meeting-media.ts:31`.
- `deferred`: 63 more units deferred due to parse errors, export name collisions or dependencies marked keep or blocked.
- `seam`: `approvalExpireJob` is public API of `@rakazo/adapter-kit` but cannot cross the bridge as declared: uses `Name`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object.
  - Which data-only function to bridge in its place: one that takes plain values (strings, numbers, plain objects) and calls it. Agree on its signature with the user.
  - Look at `packages/adapter-kit/src/background-jobs.ts:318`.
- `seam`: `callExpireJob` is public API of `@rakazo/adapter-kit` but cannot cross the bridge as declared: uses `Name`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object.
  - Which data-only function to bridge in its place: one that takes plain values (strings, numbers, plain objects) and calls it. Agree on its signature with the user.
  - Look at `packages/adapter-kit/src/background-jobs.ts:331`.
- `seam`: `cloudAgentPollJob` is public API of `@rakazo/adapter-kit` but cannot cross the bridge as declared: uses `Name`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object.
  - Which data-only function to bridge in its place: one that takes plain values (strings, numbers, plain objects) and calls it. Agree on its signature with the user.
  - Look at `packages/adapter-kit/src/background-jobs.ts:556`.
- `seam`: `computerControlExpireJob` is public API of `@rakazo/adapter-kit` but cannot cross the bridge as declared: uses `Name`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object.
  - Which data-only function to bridge in its place: one that takes plain values (strings, numbers, plain objects) and calls it. Agree on its signature with the user.
  - Look at `packages/adapter-kit/src/background-jobs.ts:285`.
- `seam`: `computerSleepJob` is public API of `@rakazo/adapter-kit` but cannot cross the bridge as declared: uses `Name`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object.
  - Which data-only function to bridge in its place: one that takes plain values (strings, numbers, plain objects) and calls it. Agree on its signature with the user.
  - Look at `packages/adapter-kit/src/background-jobs.ts:276`.
- `seam`: 1987 more public functions or classes need separate handling. See `seam` in `--json` for the reasons.

## Order by package

The full import wave includes type-only dependencies. Use the runtime plan under Start here for port order.

### 1. rakazo (`.`, node, 33 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `infra/compose/` | ready | 60 | 98 | napi-rs | Insertion-ordered maps and object keys (4); State outside the arguments (globals, environment) (2) |
| 0 | `infra/railway/` | ready | 41 | 94 | napi-rs | String offsets and slicing (1); Async and promises (5) |
| 0 | `scripts/release/` | ready | 173 | 78 | napi-rs | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 0 | `infra/ai-gateway/` | ready | 204 | 63 | napi-rs | String offsets and slicing (2); Date parsing (1) |
| 0 | `infra/sandboxes/computer/` | ready | 837 | 54 | napi-rs | String offsets and slicing (13); Dynamic typing (9) |
| 0 | `scripts/checks/` | blocked | 356 | 29 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (3) |
| 0 | `scripts/exploratory-qa/` | blocked | 621 | 24 | napi-rs | String offsets and slicing (22); Regex features the `regex` crate lacks (2) |
| 1 | `scripts/checks/ratchets/` | caution | 789 | 15 | napi-rs | String offsets and slicing (86); Regex features the `regex` crate lacks (44) |
| 7 | `scripts/` | caution | 936 | 12 | napi-rs | String offsets and slicing (11); Regex features the `regex` crate lacks (3) |

### 2. allora-devtools (`infra/devtools`, node, 0 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `infra/devtools/templates/expo-app/` | caution | 47 | 99 | napi-rs | - |
| 0 | `infra/devtools/templates/website-next/app/` | keep | 66 | 86 | keep | - |
| 0 | `infra/devtools/src/store.mjs` | ready | 65 | 81 | napi-rs | String offsets and slicing (1); State outside the arguments (globals, environment) (3) |
| 0 | `infra/devtools/templates/website/src/` | keep | 135 | 79 | keep | Date parsing (1); Number semantics (1) |
| 0 | `infra/devtools/src/proc.mjs` | ready | 89 | 73 | napi-rs | String offsets and slicing (2); Async and promises (4) |
| 1 | `infra/devtools/src/public-url.mjs` | ready | 15 | 89 | napi-rs | Async and promises (2); State outside the arguments (globals, environment) (2) |
| 1 | `infra/devtools/src/social.mjs` | caution | 626 | 28 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 2 | `infra/devtools/src/projects.mjs` | ready | 179 | 69 | napi-rs | String offsets and slicing (1); Async and promises (14) |
| 3 | `infra/devtools/src/github.mjs` | ready | 129 | 80 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (19) |
| 3 | `infra/devtools/src/builders.mjs` | ready | 261 | 61 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 4 | `infra/devtools/server.mjs` | ready | 113 | 72 | napi-rs | String offsets and slicing (1); Async and promises (11) |

### 3. @rakazo/contracts (`packages/contracts`, portable, 284 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/contracts/src/experiments.ts` | ready | 2 | 100 | wasm-bindgen | - |
| 0 | `packages/contracts/src/ids.ts` | ready | 38 | 100 | wasm-bindgen | - |
| 0 | `packages/contracts/src/labs.ts` | caution | 23 | 100 | wasm-bindgen | - |
| 0 | `packages/contracts/src/settings-scope.ts` | ready | 6 | 100 | wasm-bindgen | - |
| 0 | `packages/contracts/src/testing/` | caution | 13 | 100 | wasm-bindgen | Callback-shaped APIs (3); Clock and random numbers (3) |
| 0 | `packages/contracts/src/web-projects/` | ready | 143 | 99 | wasm-bindgen | - |
| 0 | `packages/contracts/src/meetings/` | caution | 131 | 94 | wasm-bindgen | - |
| 0 | `packages/contracts/src/personal-calendar/` | ready | 165 | 80 | wasm-bindgen | Date parsing (4); Intl and locale-aware strings (1) |
| 0 | `packages/contracts/src/text/` | ready | 87 | 79 | wasm-bindgen | String offsets and slicing (7); Regex features the `regex` crate lacks (5) |
| 1 | `packages/contracts/src/runs/` | ready | 140 | 92 | wasm-bindgen | Regex features the `regex` crate lacks (2); Clock and random numbers (1) |
| 2 | `packages/contracts/src/account/` | caution | 10436 | 0 | wasm-bindgen | String offsets and slicing (51); Regex features the `regex` crate lacks (35) |
| 3 | `packages/contracts/src/index.ts` | ready | 104 | 92 | wasm-bindgen | - |

### 4. @rakazo/cli (`apps/cli`, node, 2 test files, uses @rakazo/contracts)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `apps/cli/src/config.ts` | caution | 34 | 93 | napi-rs | Async and promises (7); State outside the arguments (globals, environment) (4) |
| 0 | `apps/cli/src/sse.ts` | caution | 24 | 89 | napi-rs | String offsets and slicing (6); Generators (2) |
| 4 | `apps/cli/src/client.ts` | ready | 98 | 88 | napi-rs | Async and promises (12); Generators (4) |
| 5 | `apps/cli/src/main.ts` | ready | 161 | 77 | napi-rs | String offsets and slicing (1); Async and promises (17) |

### 5. @rakazo/adapter-kit (`packages/adapter-kit`, portable, 126 test files, uses @rakazo/contracts)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/adapter-kit/src/email-errors.ts` | caution | 6 | 100 | wasm-bindgen | Class inheritance (1) |
| 0 | `packages/adapter-kit/src/cloud-agents.ts` | caution | 21 | 99 | wasm-bindgen | Class inheritance (2) |
| 0 | `packages/adapter-kit/src/registry.ts` | caution | 36 | 99 | wasm-bindgen | Insertion-ordered maps and object keys (1); Exceptions (1) |
| 0 | `packages/adapter-kit/src/secret-errors.ts` | caution | 17 | 99 | wasm-bindgen | Class inheritance (2) |
| 0 | `packages/adapter-kit/src/partner-program.ts` | ready | 15 | 98 | wasm-bindgen | Callback-shaped APIs (3) |
| 0 | `packages/adapter-kit/src/billing-errors.ts` | caution | 28 | 97 | wasm-bindgen | Class inheritance (4) |
| 0 | `packages/adapter-kit/src/ingress.ts` | ready | 13 | 97 | wasm-bindgen | Callback-shaped APIs (4) |
| 4 | `packages/adapter-kit/src/connector-errors.ts` | caution | 8 | 100 | wasm-bindgen | Class inheritance (1) |
| 4 | `packages/adapter-kit/src/voice-errors.ts` | caution | 10 | 100 | wasm-bindgen | Class inheritance (1) |
| 4 | `packages/adapter-kit/src/analytics.ts` | ready | 10 | 99 | wasm-bindgen | Callback-shaped APIs (2) |
| 4 | `packages/adapter-kit/src/sandbox-errors.ts` | caution | 122 | 92 | wasm-bindgen | Class inheritance (12) |
| 4 | `packages/adapter-kit/src/model-errors.ts` | ready | 155 | 76 | wasm-bindgen | Regex features the `regex` crate lacks (11); String offsets and slicing (1) |
| 4 | `packages/adapter-kit/src/types.ts` | caution | 1303 | 44 | wasm-bindgen | Callback-shaped APIs (28); Class inheritance (1) |
| 5 | `packages/adapter-kit/src/adapter-context.ts` | caution | 15 | 100 | wasm-bindgen | - |
| 5 | `packages/adapter-kit/src/paid-services.ts` | ready | 54 | 97 | wasm-bindgen | Callback-shaped APIs (3) |
| 5 | `packages/adapter-kit/src/personal-calendar.ts` | ready | 17 | 97 | wasm-bindgen | Callback-shaped APIs (2) |
| 5 | `packages/adapter-kit/src/decisions.ts` | caution | 40 | 96 | wasm-bindgen | Callback-shaped APIs (2); Class inheritance (1) |
| 5 | `packages/adapter-kit/src/media-generation.ts` | caution | 32 | 95 | wasm-bindgen | Callback-shaped APIs (3); Class inheritance (1) |
| 5 | `packages/adapter-kit/src/meetings.ts` | caution | 44 | 91 | wasm-bindgen | Callback-shaped APIs (10); Class inheritance (1) |
| 5 | `packages/adapter-kit/src/payments.ts` | caution | 130 | 88 | wasm-bindgen | Callback-shaped APIs (11); Class inheritance (2) |
| 5 | `packages/adapter-kit/src/background-jobs.ts` | ready | 494 | 83 | wasm-bindgen | Async and promises (4); Dynamic typing (1) |
| 6 | `packages/adapter-kit/src/meeting-calendar.ts` | caution | 62 | 90 | wasm-bindgen | Callback-shaped APIs (10); Class inheritance (3) |
| 6 | `packages/adapter-kit/src/interfaces.ts` | ready | 574 | 71 | wasm-bindgen | Callback-shaped APIs (189) |
| 7 | `packages/adapter-kit/src/messaging-installations.ts` | caution | 36 | 93 | wasm-bindgen | Callback-shaped APIs (7); Class inheritance (1) |
| 8 | `packages/adapter-kit/src/index.ts` | ready | 24 | 94 | wasm-bindgen | - |

### 6. @rakazo/logging (`packages/logging`, node, 125 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/logging/src/reported-errors.ts` | caution | 13 | 96 | napi-rs | Insertion-ordered maps and object keys (1) |
| 0 | `packages/logging/src/ids.ts` | ready | 35 | 89 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `packages/logging/src/types.ts` | ready | 54 | 80 | napi-rs | Callback-shaped APIs (11) |
| 0 | `packages/logging/src/redaction.ts` | ready | 254 | 62 | napi-rs | Regexes built at runtime (13); Regex features the `regex` crate lacks (2) |
| 1 | `packages/logging/src/context.ts` | ready | 18 | 100 | napi-rs | Callback-shaped APIs (1) |
| 1 | `packages/logging/src/test-sink.ts` | caution | 13 | 100 | napi-rs | - |
| 1 | `packages/logging/src/bounded-event.ts` | ready | 74 | 95 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (2) |
| 1 | `packages/logging/src/serialize-error.ts` | ready | 54 | 88 | napi-rs | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 1 | `packages/logging/src/sink-guard.ts` | ready | 65 | 88 | napi-rs | Callback-shaped APIs (3); State outside the arguments (globals, environment) (3) |
| 1 | `packages/logging/src/monitoring.ts` | ready | 282 | 53 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (2) |
| 2 | `packages/logging/src/correlation.ts` | ready | 51 | 100 | napi-rs | - |
| 2 | `packages/logging/src/pseudonym.ts` | ready | 8 | 100 | napi-rs | State outside the arguments (globals, environment) (1) |
| 2 | `packages/logging/src/axiom-sink.ts` | caution | 36 | 97 | napi-rs | Async and promises (2); Callback-shaped APIs (2) |
| 2 | `packages/logging/src/console-sink.ts` | caution | 45 | 91 | napi-rs | String offsets and slicing (3); Insertion-ordered maps and object keys (2) |
| 2 | `packages/logging/src/logger.ts` | caution | 124 | 77 | napi-rs | Async and promises (5); Insertion-ordered maps and object keys (2) |
| 3 | `packages/logging/src/console-logger.ts` | caution | 7 | 100 | napi-rs | - |
| 3 | `packages/logging/src/env.ts` | caution | 41 | 100 | napi-rs | Dynamic typing (1); State outside the arguments (globals, environment) (1) |
| 3 | `packages/logging/src/event-loop.ts` | caution | 27 | 100 | napi-rs | Callback-shaped APIs (2) |
| 3 | `packages/logging/src/expected-failures.ts` | caution | 7 | 100 | napi-rs | - |
| 3 | `packages/logging/src/best-effort.ts` | caution | 15 | 91 | napi-rs | Async and promises (2); Exceptions (1) |
| 3 | `packages/logging/src/hono.ts` | caution | 55 | 91 | napi-rs | Async and promises (3); Exceptions (2) |
| 3 | `packages/logging/src/jobs.ts` | ready | 134 | 89 | napi-rs | Async and promises (3); Dynamic typing (1) |
| 3 | `packages/logging/src/sentry.ts` | ready | 184 | 80 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (8) |
| 4 | `packages/logging/src/index.ts` | ready | 54 | 94 | napi-rs | - |
| 4 | `packages/logging/src/axiom.ts` | caution | 85 | 90 | napi-rs | Async and promises (5); State outside the arguments (globals, environment) (2) |

### 7. @rakazo/ui-tokens (`packages/ui-tokens`, node, 26 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/ui-tokens/src/index.ts` | ready | 482 | 76 | napi-rs | Insertion-ordered maps and object keys (2); State outside the arguments (globals, environment) (1) |
| 1 | `packages/ui-tokens/src/generate-css.ts` | ready | 4 | 100 | napi-rs | URL and encoding APIs (1) |
| 1 | `packages/ui-tokens/scripts/` | ready | 79 | 89 | napi-rs | Async and promises (29); URL and encoding APIs (2) |

### 8. @rakazo/core (`packages/core`, node, 761 test files, uses @rakazo/contracts, @rakazo/ui-tokens)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/core/src/deployment/` | ready | 602 | 54 | napi-rs | String offsets and slicing (8); Regex features the `regex` crate lacks (4) |
| 1 | `packages/core/src/web-projects/` | caution | 2013 | 0 | napi-rs | String offsets and slicing (35); Regex features the `regex` crate lacks (13) |
| 3 | `packages/core/src/node/` | caution | 1883 | 0 | napi-rs | String offsets and slicing (10); Regex features the `regex` crate lacks (4) |
| 4 | `packages/core/src/meetings/` | ready | 17 | 100 | napi-rs | - |
| 4 | `packages/core/src/locale/` | ready | 144 | 87 | napi-rs | Intl and locale-aware strings (3); Async and promises (2) |
| 4 | `packages/core/src/account/` | caution | 590 | 27 | napi-rs | String offsets and slicing (10); Date parsing (2) |
| 4 | `packages/core/src/plot/` | caution | 924 | 20 | napi-rs | String offsets and slicing (8); Intl and locale-aware strings (5) |
| 4 | `packages/core/src/asks/` | caution | 13695 | 0 | napi-rs | String offsets and slicing (190); Regex features the `regex` crate lacks (119) |
| 4 | `packages/core/src/calls/` | caution | 1257 | 0 | napi-rs | Regex features the `regex` crate lacks (37); String offsets and slicing (26) |
| 5 | `packages/core/src/pages/` | ready | 73 | 100 | napi-rs | Insertion-ordered maps and object keys (1); JSON round-trips (1) |
| 5 | `packages/core/src/peers/` | ready | 257 | 74 | napi-rs | String offsets and slicing (3); Intl and locale-aware strings (2) |
| 5 | `packages/core/src/billing/` | ready | 125 | 63 | napi-rs | Regex features the `regex` crate lacks (10); String offsets and slicing (5) |
| 5 | `packages/core/src/computers/` | caution | 448 | 32 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (3) |
| 5 | `packages/core/src/skills/` | caution | 725 | 26 | napi-rs | String offsets and slicing (31); Regex features the `regex` crate lacks (7) |
| 5 | `packages/core/src/routines/` | caution | 818 | 0 | napi-rs | String offsets and slicing (18); Date parsing (17) |
| 6 | `packages/core/src/composer/` | caution | 1060 | 10 | napi-rs | String offsets and slicing (48); Regex features the `regex` crate lacks (12) |
| 6 | `packages/core/src/agent-import/` | caution | 2771 | 0 | napi-rs | String offsets and slicing (71); Regex features the `regex` crate lacks (56) |
| 7 | `packages/core/src/index.ts` | ready | 166 | 91 | napi-rs | - |

### 9. @rakazo/sandbox-supervisor (`infra/sandboxes/supervisor`, node, 26 test files, uses @rakazo/core, @rakazo/logging)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `infra/sandboxes/supervisor/src/computer-locale.ts` | ready | 44 | 95 | napi-rs | Intl and locale-aware strings (2); Insertion-ordered maps and object keys (2) |
| 0 | `infra/sandboxes/supervisor/src/computer-gpu.ts` | ready | 77 | 92 | napi-rs | Regex features the `regex` crate lacks (1); Callback-shaped APIs (1) |
| 0 | `infra/sandboxes/supervisor/src/egress-probe.ts` | ready | 115 | 86 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `infra/sandboxes/supervisor/src/home-ownership.ts` | caution | 226 | 78 | napi-rs | String offsets and slicing (1); Async and promises (32) |
| 4 | `infra/sandboxes/supervisor/src/request-failures.ts` | caution | 8 | 100 | napi-rs | String offsets and slicing (1) |
| 4 | `infra/sandboxes/supervisor/src/computer-spec.ts` | caution | 705 | 28 | napi-rs | String offsets and slicing (14); Regex features the `regex` crate lacks (7) |
| 5 | `infra/sandboxes/supervisor/src/computer-limits.ts` | caution | 41 | 100 | napi-rs | Async and promises (2); Insertion-ordered maps and object keys (1) |
| 5 | `infra/sandboxes/supervisor/src/computer-image.ts` | caution | 122 | 77 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 5 | `infra/sandboxes/supervisor/src/supervisor-logic.ts` | caution | 708 | 32 | napi-rs | Regex features the `regex` crate lacks (8); String offsets and slicing (2) |
| 6 | `infra/sandboxes/supervisor/src/locks.ts` | caution | 19 | 93 | napi-rs | Insertion-ordered maps and object keys (3); Async and promises (3) |
| 6 | `infra/sandboxes/supervisor/src/exec.ts` | caution | 208 | 79 | napi-rs | String offsets and slicing (2); Async and promises (23) |
| 8 | `infra/sandboxes/supervisor/src/egress-report.ts` | ready | 25 | 93 | napi-rs | Async and promises (2); State outside the arguments (globals, environment) (2) |
| 8 | `infra/sandboxes/supervisor/src/context.ts` | caution | 72 | 79 | napi-rs | State outside the arguments (globals, environment) (13); Async and promises (2) |
| 9 | `infra/sandboxes/supervisor/src/request-limits.ts` | ready | 32 | 100 | napi-rs | Async and promises (1) |
| 9 | `infra/sandboxes/supervisor/src/computer-control.ts` | caution | 78 | 96 | napi-rs | String offsets and slicing (1); Async and promises (3) |
| 9 | `infra/sandboxes/supervisor/src/identity.ts` | ready | 70 | 88 | napi-rs | Async and promises (10); Class inheritance (1) |
| 9 | `infra/sandboxes/supervisor/src/egress.ts` | ready | 71 | 86 | napi-rs | State outside the arguments (globals, environment) (7); Async and promises (3) |
| 10 | `infra/sandboxes/supervisor/src/networks.ts` | ready | 269 | 61 | napi-rs | Regex features the `regex` crate lacks (7); Async and promises (64) |
| 11 | `infra/sandboxes/supervisor/src/readiness.ts` | ready | 59 | 97 | napi-rs | Async and promises (12); Exceptions (2) |
| 11 | `infra/sandboxes/supervisor/src/screens.ts` | ready | 215 | 80 | napi-rs | Async and promises (23); Insertion-ordered maps and object keys (4) |
| 12 | `infra/sandboxes/supervisor/src/routes.ts` | caution | 1143 | 37 | napi-rs | String offsets and slicing (1); Async and promises (124) |
| 13 | `infra/sandboxes/supervisor/src/index.ts` | ready | 51 | 88 | napi-rs | Async and promises (6); State outside the arguments (globals, environment) (5) |

### 10. @rakazo/updater (`infra/updater`, node, 17 test files, uses @rakazo/contracts, @rakazo/core, @rakazo/logging)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 8 | `infra/updater/src/updater-logic.ts` | ready | 194 | 74 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (4) |
| 9 | `infra/updater/src/schedule.ts` | caution | 45 | 96 | napi-rs | Async and promises (8); Callback-shaped APIs (3) |
| 9 | `infra/updater/src/runtime-state.ts` | caution | 439 | 53 | napi-rs | String offsets and slicing (8); Regex features the `regex` crate lacks (6) |
| 9 | `infra/updater/src/index.ts` | caution | 896 | 38 | napi-rs | Regex features the `regex` crate lacks (2); Async and promises (93) |

### 11. @rakazo/db (`packages/db`, node, 316 test files, uses @rakazo/adapter-kit, @rakazo/contracts, @rakazo/core, @rakazo/logging)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 9 | `packages/db/src/account/` | caution | 18000 | 0 | napi-rs | String offsets and slicing (43); Date parsing (28) |
| 10 | `packages/db/src/speech/` | caution | 160 | 91 | napi-rs | Async and promises (21); Exceptions (10) |
| 10 | `packages/db/src/models/` | ready | 675 | 71 | napi-rs | Async and promises (37); Insertion-ordered maps and object keys (4) |
| 10 | `packages/db/src/messaging/` | ready | 317 | 58 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 11 | `packages/db/src/index.ts` | ready | 103 | 92 | napi-rs | - |

### 12. @rakazo/auth (`packages/auth`, node, 18 test files, uses @rakazo/adapter-kit, @rakazo/contracts, @rakazo/core, @rakazo/db, @rakazo/logging, @rakazo/ui-tokens)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/auth/src/passkey.ts` | ready | 38 | 100 | napi-rs | URL and encoding APIs (2); Insertion-ordered maps and object keys (1) |
| 0 | `packages/auth/src/apple-client-secret.ts` | ready | 89 | 95 | napi-rs | Date parsing (1); Callback-shaped APIs (1) |
| 0 | `packages/auth/src/account-export-token.ts` | ready | 26 | 88 | napi-rs | Date parsing (1); Async and promises (4) |
| 0 | `packages/auth/src/social-callback-protection.ts` | caution | 62 | 85 | napi-rs | Date parsing (1); Async and promises (8) |
| 0 | `packages/auth/src/locales/` | ready | 952 | 79 | napi-rs | - |
| 4 | `packages/auth/src/social-presentation.ts` | ready | 41 | 100 | napi-rs | - |
| 4 | `packages/auth/src/api-keys.ts` | ready | 56 | 95 | napi-rs | Async and promises (4); Callback-shaped APIs (2) |
| 5 | `packages/auth/src/social.ts` | ready | 212 | 89 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (2) |
| 8 | `packages/auth/src/breached-password.ts` | ready | 66 | 78 | napi-rs | String offsets and slicing (3); Async and promises (5) |
| 8 | `packages/auth/src/email-copy/` | ready | 223 | 71 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 9 | `packages/auth/scripts/` | ready | 29 | 93 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (1) |
| 9 | `packages/auth/src/email.tsx` | keep | 334 | 69 | keep | Regex features the `regex` crate lacks (2); Async and promises (2) |
| 10 | `packages/auth/src/organization-invitation-email.tsx` | keep | 44 | 100 | keep | - |
| 10 | `packages/auth/src/plugin-submission-email.tsx` | keep | 95 | 100 | keep | - |
| 10 | `packages/auth/src/referral-email.tsx` | keep | 31 | 100 | keep | - |
| 10 | `packages/auth/src/home-deletion-email.tsx` | keep | 34 | 99 | keep | Intl and locale-aware strings (1) |
| 10 | `packages/auth/src/agent-import-email.tsx` | keep | 33 | 97 | keep | Intl and locale-aware strings (1); URL and encoding APIs (1) |
| 10 | `packages/auth/src/model-connection-email.tsx` | keep | 33 | 97 | keep | Intl and locale-aware strings (1); URL and encoding APIs (1) |
| 10 | `packages/auth/src/welcome-email.tsx` | keep | 77 | 96 | keep | Intl and locale-aware strings (1); Insertion-ordered maps and object keys (1) |
| 12 | `packages/auth/src/token-storage.ts` | caution | 70 | 92 | napi-rs | Async and promises (9); Insertion-ordered maps and object keys (1) |
| 12 | `packages/auth/src/directory.ts` | caution | 116 | 77 | napi-rs | Async and promises (9); Callback-shaped APIs (2) |
| 13 | `packages/auth/src/oidc.ts` | ready | 275 | 65 | napi-rs | Date parsing (1); Async and promises (30) |
| 14 | `packages/auth/src/account-security.ts` | ready | 134 | 75 | napi-rs | Date parsing (1); Async and promises (18) |
| 15 | `packages/auth/src/identity-confirmation.ts` | ready | 156 | 63 | napi-rs | Date parsing (3); String offsets and slicing (1) |
| 16 | `packages/auth/src/index.ts` | caution | 1016 | 22 | napi-rs | Date parsing (1); Async and promises (107) |

### 13. @rakazo/i18n (`packages/i18n`, node, 16 test files, uses @rakazo/contracts, @rakazo/core)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/i18n/src/computer-preview.ts` | ready | 15 | 100 | napi-rs | - |
| 0 | `packages/i18n/src/bot-removal.ts` | ready | 23 | 96 | napi-rs | - |
| 4 | `packages/i18n/src/model-disconnect.ts` | caution | 54 | 100 | napi-rs | - |
| 4 | `packages/i18n/src/page-review.ts` | ready | 21 | 100 | napi-rs | - |
| 4 | `packages/i18n/src/search.ts` | caution | 16 | 100 | napi-rs | - |
| 4 | `packages/i18n/src/routine-approval.ts` | ready | 45 | 96 | napi-rs | - |
| 4 | `packages/i18n/src/model-provider.ts` | caution | 15 | 95 | napi-rs | - |
| 4 | `packages/i18n/src/thinking-level.ts` | caution | 11 | 92 | napi-rs | - |
| 4 | `packages/i18n/src/computer-usage.ts` | ready | 82 | 90 | napi-rs | Intl and locale-aware strings (2) |
| 8 | `packages/i18n/src/identity-display.ts` | ready | 14 | 100 | napi-rs | - |
| 8 | `packages/i18n/src/plugin-catalog.ts` | ready | 45 | 100 | napi-rs | - |
| 8 | `packages/i18n/src/user-error.ts` | ready | 73 | 99 | napi-rs | Dynamic typing (1) |
| 8 | `packages/i18n/src/run-error.ts` | ready | 234 | 96 | napi-rs | - |
| 8 | `packages/i18n/src/vault.ts` | ready | 179 | 94 | napi-rs | - |
| 8 | `packages/i18n/src/billing.ts` | ready | 54 | 92 | napi-rs | Intl and locale-aware strings (1); Date parsing (1) |
| 8 | `packages/i18n/src/activity.ts` | ready | 56 | 91 | napi-rs | Date parsing (1); Clock and random numbers (1) |
| 8 | `packages/i18n/src/cron.ts` | ready | 74 | 86 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (1) |
| 8 | `packages/i18n/src/meeting.ts` | ready | 87 | 86 | napi-rs | String offsets and slicing (2); Intl and locale-aware strings (1) |

### 14. @rakazo/memory (`packages/memory`, node, 4 test files, uses @rakazo/adapter-kit, @rakazo/core, @rakazo/db)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 12 | `packages/memory/src/index.ts` | caution | 163 | 78 | napi-rs | String offsets and slicing (3); Async and promises (16) |

### 15. @rakazo/page-kit (`packages/page-kit`, node, 20 test files, uses @rakazo/contracts, @rakazo/core, @rakazo/ui-tokens)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/page-kit/src/runtime-build.ts` | ready | 21 | 100 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `packages/page-kit/src/components.ts` | ready | 99 | 99 | napi-rs | Insertion-ordered maps and object keys (1) |
| 0 | `packages/page-kit/src/compile.ts` | ready | 30 | 90 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `packages/page-kit/src/icon-names.ts` | caution | 169 | 87 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (3) |
| 0 | `packages/page-kit/src/kit/locales/` | ready | 1177 | 73 | napi-rs | - |
| 1 | `packages/page-kit/src/guide.ts` | ready | 138 | 97 | napi-rs | Insertion-ordered maps and object keys (1) |
| 1 | `packages/page-kit/src/shadow.ts` | ready | 44 | 91 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (1) |
| 4 | `packages/page-kit/src/validate.ts` | ready | 372 | 61 | napi-rs | String offsets and slicing (18); Regex features the `regex` crate lacks (1) |
| 4 | `packages/page-kit/src/kit/` | keep | 7038 | 0 | keep | String offsets and slicing (51); Regex features the `regex` crate lacks (21) |
| 5 | `packages/page-kit/src/runtime.tsx` | keep | 198 | 83 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |

### 16. @rakazo/adapters (`packages/adapters`, node, 709 test files, uses @rakazo/adapter-kit, @rakazo/contracts, @rakazo/core, @rakazo/db, @rakazo/logging, @rakazo/page-kit)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/adapters/src/providers/meeting-link/google-meet/` | caution | 9 | 100 | napi-rs | - |
| 0 | `packages/adapters/src/providers/meeting-link/zoom/` | caution | 9 | 92 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `packages/adapters/src/providers/computer/wuying/wuying-screen/` | ready | 73 | 90 | napi-rs | String offsets and slicing (1); Reflection and prototypes (2) |
| 0 | `packages/adapters/src/providers/meeting-link/microsoft-teams/` | caution | 19 | 87 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 4 | `packages/adapters/src/runs/` | caution | 7 | 100 | napi-rs | - |
| 9 | `packages/adapters/src/providers/meeting/emulator/` | caution | 47 | 99 | napi-rs | Async and promises (8); Clock and random numbers (3) |
| 9 | `packages/adapters/src/providers/ingress/manual/` | caution | 14 | 97 | napi-rs | Async and promises (3); Exceptions (1) |
| 9 | `packages/adapters/src/providers/partner-program/dub/` | caution | 65 | 92 | napi-rs | String offsets and slicing (1); Async and promises (10) |
| 9 | `packages/adapters/src/providers/ingress/tailscale/` | caution | 113 | 83 | napi-rs | Async and promises (14); Dynamic typing (2) |
| 9 | `packages/adapters/src/providers/email/resend/` | caution | 139 | 81 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 9 | `packages/adapters/src/providers/key/aws-kms/` | caution | 124 | 77 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 9 | `packages/adapters/src/analytics/` | caution | 105 | 76 | napi-rs | String offsets and slicing (5); Async and promises (7) |
| 9 | `packages/adapters/src/providers/email/smtp/` | caution | 190 | 74 | napi-rs | Async and promises (12); Insertion-ordered maps and object keys (5) |
| 9 | `packages/adapters/src/providers/payment-wallet/link/` | caution | 545 | 46 | napi-rs | Date parsing (2); String offsets and slicing (1) |
| 9 | `packages/adapters/src/providers/meeting/recall/` | caution | 1235 | 4 | napi-rs | Date parsing (9); String offsets and slicing (7) |
| 9 | `packages/adapters/src/providers/billing/stripe/` | caution | 1705 | 0 | napi-rs | String offsets and slicing (9); Date parsing (2) |
| 10 | `packages/adapters/src/ingress/` | caution | 47 | 100 | napi-rs | State outside the arguments (globals, environment) (3); Exceptions (5) |
| 12 | `packages/adapters/src/locks/` | caution | 30 | 93 | napi-rs | Async and promises (3); Callback-shaped APIs (2) |
| 12 | `packages/adapters/src/webhooks/` | ready | 257 | 64 | napi-rs | Date parsing (2); String offsets and slicing (1) |
| 12 | `packages/adapters/src/meetings/` | caution | 1120 | 5 | napi-rs | Date parsing (18); String offsets and slicing (5) |
| 13 | `packages/adapters/src/meetings/calendar/` | caution | 1258 | 6 | napi-rs | Date parsing (11); String offsets and slicing (3) |
| 14 | `packages/adapters/src/providers/agent-cli/opencode/` | ready | 69 | 100 | napi-rs | Async and promises (4); JSON round-trips (1) |
| 14 | `packages/adapters/src/providers/site-check/lighthouse/` | ready | 50 | 100 | napi-rs | - |
| 14 | `packages/adapters/src/providers/site-check/pa11y/` | ready | 40 | 100 | napi-rs | - |
| 14 | `packages/adapters/src/providers/voice/scripted/` | caution | 60 | 99 | napi-rs | Async and promises (4); State outside the arguments (globals, environment) (1) |
| 14 | `packages/adapters/src/providers/site-check/playwright/` | ready | 176 | 98 | napi-rs | - |
| 14 | `packages/adapters/src/providers/computer/none/` | caution | 136 | 95 | napi-rs | Async and promises (14); Exceptions (1) |
| 14 | `packages/adapters/src/approvals/` | caution | 146996 | 0 | napi-rs | String offsets and slicing (860); Regex features the `regex` crate lacks (353) |
| 15 | `packages/adapters/src/email/` | caution | 433 | 46 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (2) |
| 16 | `packages/adapters/src/index.ts` | ready | 347 | 86 | napi-rs | - |

### 17. @rakazo/api (`apps/api`, node, 270 test files, uses @rakazo/adapter-kit, @rakazo/adapters, @rakazo/auth, @rakazo/contracts, @rakazo/core, @rakazo/db, @rakazo/logging, @rakazo/memory, @rakazo/page-kit)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 8 | `apps/api/src/client-error-status.ts` | ready | 13 | 99 | napi-rs | - |
| 9 | `apps/api/src/messaging/intake/` | ready | 97 | 87 | napi-rs | String offsets and slicing (1); Date parsing (1) |
| 17 | `apps/api/src/spaces/` | ready | 593 | 61 | napi-rs | Async and promises (124); Insertion-ordered maps and object keys (3) |
| 18 | `apps/api/src/rpc-errors.ts` | ready | 144 | 91 | napi-rs | String offsets and slicing (1); Exceptions (13) |
| 18 | `apps/api/src/voice/` | ready | 264 | 78 | napi-rs | Async and promises (9); Insertion-ordered maps and object keys (1) |
| 18 | `apps/api/src/env.ts` | ready | 435 | 69 | napi-rs | Regex features the `regex` crate lacks (7); URL and encoding APIs (2) |
| 18 | `apps/api/src/routines/` | ready | 481 | 56 | napi-rs | Date parsing (3); String offsets and slicing (1) |
| 18 | `apps/api/src/account/` | caution | 34420 | 0 | napi-rs | String offsets and slicing (93); Date parsing (60) |
| 18 | `apps/api/src/billing/` | caution | 1579 | 0 | napi-rs | Regex features the `regex` crate lacks (2); Date parsing (2) |
| 19 | `apps/api/src/router-test-support.ts` | caution | 32 | 100 | napi-rs | Async and promises (2); Exceptions (1) |
| 19 | `apps/api/src/meetings/media/` | caution | 834 | 44 | napi-rs | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 19 | `apps/api/src/cli/admin/` | caution | 867 | 37 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 20 | `apps/api/src/app.ts` | caution | 941 | 52 | napi-rs | Async and promises (41); URL and encoding APIs (5) |
| 20 | `apps/api/src/cli/` | caution | 1173 | 9 | napi-rs | String offsets and slicing (8); Regex features the `regex` crate lacks (4) |
| 21 | `apps/api/src/index.ts` | ready | 61 | 87 | napi-rs | Async and promises (8); Callback-shaped APIs (1) |

### 18. @rakazo/desktop (`apps/desktop`, node, 60 test files, uses @rakazo/adapters, @rakazo/contracts, @rakazo/core, @rakazo/logging, @rakazo/ui-tokens)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `apps/desktop/src/preload/` | ready | 117 | 97 | napi-rs | - |
| 0 | `apps/desktop/src/setup-renderer/` | ready | 473 | 57 | napi-rs | String offsets and slicing (3); Intl and locale-aware strings (2) |
| 0 | `apps/desktop/src/main/locales/` | caution | 3581 | 19 | napi-rs | - |
| 15 | `apps/desktop/src/main/` | caution | 8697 | 0 | napi-rs | String offsets and slicing (40); Regex features the `regex` crate lacks (19) |
| 16 | `apps/desktop/scripts/` | ready | 176 | 65 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |

### 19. @rakazo/worker (`apps/worker`, node, 1 test file, uses @rakazo/adapter-kit, @rakazo/adapters, @rakazo/auth, @rakazo/contracts, @rakazo/core, @rakazo/db, @rakazo/logging, @rakazo/memory)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 5 | `apps/worker/src/health.ts` | ready | 52 | 98 | napi-rs | Async and promises (3); Callback-shaped APIs (1) |
| 6 | `apps/worker/src/health-check.ts` | ready | 9 | 100 | napi-rs | Exceptions (1); JSON round-trips (1) |
| 17 | `apps/worker/src/index.ts` | ready | 348 | 71 | napi-rs | Async and promises (27); State outside the arguments (globals, environment) (27) |

### 20. @rakazo/testkit (`packages/testkit`, node, 127 test files, uses @rakazo/api, @rakazo/sandbox-supervisor, @rakazo/adapter-kit, @rakazo/adapters, @rakazo/contracts, @rakazo/core, @rakazo/db, @rakazo/logging, @rakazo/page-kit)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/testkit/src/infra/` | ready | 22 | 100 | napi-rs | Exceptions (1) |
| 0 | `packages/testkit/src/model-connection-fixture.ts` | ready | 28 | 100 | napi-rs | Async and promises (1); Exceptions (1) |
| 0 | `packages/testkit/src/pin-secret-store.ts` | caution | 6 | 100 | napi-rs | Insertion-ordered maps and object keys (1); State outside the arguments (globals, environment) (1) |
| 0 | `packages/testkit/src/lingui-core-macro.ts` | ready | 112 | 68 | napi-rs | String offsets and slicing (3); Regexes built at runtime (1) |
| 1 | `packages/testkit/src/lingui-react-macro.ts` | ready | 5 | 100 | napi-rs | - |
| 9 | `packages/testkit/src/model-emulator.ts` | caution | 204 | 88 | napi-rs | Async and promises (10); Callback-shaped APIs (4) |
| 9 | `packages/testkit/src/apps/` | caution | 2075 | 0 | napi-rs | String offsets and slicing (16); Regex features the `regex` crate lacks (12) |
| 12 | `packages/testkit/src/system-db.ts` | ready | 1 | 100 | napi-rs | - |
| 12 | `packages/testkit/src/pin-test-env.ts` | ready | 93 | 69 | napi-rs | String offsets and slicing (1); State outside the arguments (globals, environment) (37) |
| 13 | `packages/testkit/src/discard-bot-intro.ts` | caution | 84 | 91 | napi-rs | Async and promises (13); Callback-shaped APIs (3) |
| 17 | `packages/testkit/src/index.ts` | caution | 6 | 100 | napi-rs | - |
| 17 | `packages/testkit/src/plugin-marketplace-fixture.ts` | caution | 177 | 76 | napi-rs | String offsets and slicing (1); Async and promises (4) |
| 17 | `packages/testkit/src/page-browser-bench/` | ready | 469 | 54 | napi-rs | String offsets and slicing (3); Async and promises (12) |
| 17 | `packages/testkit/src/computers/` | caution | 653 | 44 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (1) |
| 18 | `packages/testkit/src/evals/` | caution | 12603 | 0 | napi-rs | Regex features the `regex` crate lacks (74); String offsets and slicing (44) |
| 19 | `packages/testkit/src/flows/` | caution | 1543 | 0 | napi-rs | String offsets and slicing (8); Date parsing (7) |
| 21 | `packages/testkit/src/cli/` | caution | 3164 | 0 | napi-rs | String offsets and slicing (31); Regex features the `regex` crate lacks (3) |
| 22 | `packages/testkit/src/screenshots/` | caution | 3644 | 0 | napi-rs | String offsets and slicing (25); Regex features the `regex` crate lacks (10) |
| 23 | `packages/testkit/src/performance/` | caution | 2419 | 0 | napi-rs | String offsets and slicing (10); Intl and locale-aware strings (1) |

### 21. @rakazo/ui-web (`packages/ui-web`, node, 26 test files, uses @rakazo/contracts, @rakazo/core, @rakazo/ui-tokens)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 4 | `packages/ui-web/src/copy-text.ts` | keep | 83 | 98 | keep | Async and promises (3); Callback-shaped APIs (2) |
| 8 | `packages/ui-web/src/logo-avatar-body.tsx` | keep | 207 | 97 | keep | - |
| 8 | `packages/ui-web/src/bot-avatar-activity.tsx` | keep | 39 | 95 | keep | Callback-shaped APIs (4) |
| 8 | `packages/ui-web/src/lib/` | caution | 50 | 87 | napi-rs | Clock and random numbers (1) |
| 9 | `packages/ui-web/src/app-mark-stack.tsx` | keep | 66 | 100 | keep | - |
| 9 | `packages/ui-web/src/section-heading.tsx` | keep | 30 | 98 | keep | - |
| 9 | `packages/ui-web/src/hooks/` | keep | 142 | 87 | keep | State outside the arguments (globals, environment) (4); Insertion-ordered maps and object keys (1) |
| 10 | `packages/ui-web/src/logo-avatar.tsx` | keep | 259 | 97 | keep | Dynamic typing (2); Number semantics (1) |
| 10 | `packages/ui-web/src/components/ui/` | keep | 3752 | 0 | keep | Callback-shaped APIs (9); Dynamic typing (1) |
| 11 | `packages/ui-web/src/copy-text-fallback.tsx` | keep | 31 | 100 | keep | Callback-shaped APIs (1) |
| 11 | `packages/ui-web/src/model-settings-fields.tsx` | keep | 133 | 100 | keep | Callback-shaped APIs (5) |
| 11 | `packages/ui-web/src/bot-avatar.tsx` | keep | 389 | 88 | keep | Regex features the `regex` crate lacks (1); Callback-shaped APIs (3) |
| 12 | `packages/ui-web/src/group-avatar.tsx` | keep | 114 | 100 | keep | String offsets and slicing (1); Number semantics (3) |
| 13 | `packages/ui-web/src/index.ts` | ready | 61 | 93 | napi-rs | - |

### 22. @rakazo/www (`apps/www`, node, 1 test file, uses @rakazo/contracts, @rakazo/core, @rakazo/ui-web)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `apps/www/src/brand.ts` | ready | 33 | 100 | napi-rs | - |
| 0 | `apps/www/src/layouts/` | keep | 4 | 100 | keep | - |
| 0 | `apps/www/src/marketing-content.stub.ts` | ready | 1 | 100 | napi-rs | - |
| 0 | `apps/www/src/subscription-faq.ts` | ready | 5 | 100 | napi-rs | - |
| 0 | `apps/www/www-port.mjs` | caution | 8 | 98 | napi-rs | Regex features the `regex` crate lacks (1); State outside the arguments (globals, environment) (1) |
| 0 | `apps/www/src/docs.ts` | ready | 95 | 96 | napi-rs | - |
| 0 | `apps/www/scripts/` | ready | 67 | 93 | napi-rs | Async and promises (4); State outside the arguments (globals, environment) (2) |
| 0 | `apps/www/src/site.ts` | ready | 28 | 90 | napi-rs | - |
| 0 | `apps/www/src/docs-callouts.ts` | ready | 71 | 88 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 1 | `apps/www/src/demo.ts` | ready | 305 | 93 | napi-rs | - |
| 1 | `apps/www/src/marketing-site.ts` | ready | 35 | 92 | napi-rs | Callback-shaped APIs (4); Async and promises (1) |
| 1 | `apps/www/src/docs-links.ts` | ready | 18 | 89 | napi-rs | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 1 | `apps/www/src/i18n/` | caution | 8004 | 0 | napi-rs | String offsets and slicing (2); Insertion-ordered maps and object keys (1) |
| 2 | `apps/www/src/sitemap.ts` | caution | 14 | 100 | napi-rs | URL and encoding APIs (1) |
| 2 | `apps/www/src/agent-content.ts` | ready | 146 | 88 | napi-rs | String offsets and slicing (1); Number semantics (1) |
| 3 | `apps/www/middleware.ts` | caution | 56 | 94 | napi-rs | URL and encoding APIs (4) |
| 3 | `apps/www/src/agent-index.ts` | ready | 87 | 93 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (1) |
| 3 | `apps/www/src/build-checks.ts` | caution | 66 | 88 | napi-rs | String offsets and slicing (1); URL and encoding APIs (6) |
| 3 | `apps/www/src/pages/docs/` | keep | 112 | 88 | keep | String offsets and slicing (1); Async and promises (8) |
| 4 | `apps/www/src/pages/` | keep | 33 | 96 | keep | Async and promises (4); URL and encoding APIs (1) |
| 4 | `apps/www/src/pricing.ts` | ready | 226 | 81 | napi-rs | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 5 | `apps/www/src/analytics.ts` | caution | 19 | 98 | napi-rs | - |
| 5 | `apps/www/src/structured-data.ts` | ready | 209 | 93 | napi-rs | URL and encoding APIs (3); Dynamic typing (1) |
| 5 | `apps/www/src/github.ts` | ready | 146 | 65 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (3) |
| 6 | `apps/www/src/support-chat.ts` | ready | 15 | 100 | napi-rs | - |
| 6 | `apps/www/api/` | caution | 25 | 98 | napi-rs | Async and promises (2); URL and encoding APIs (1) |
| 14 | `apps/www/src/components/` | keep | 1686 | 22 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (6) |

### 23. @rakazo/chat-ui (`packages/chat-ui`, node, 20 test files, uses @rakazo/contracts, @rakazo/core, @rakazo/ui-tokens, @rakazo/ui-web)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `packages/chat-ui/src/enriched-markdown-test-stub.tsx` | keep | 4 | 100 | keep | - |
| 0 | `packages/chat-ui/src/icons.tsx` | keep | 55 | 100 | keep | - |
| 0 | `packages/chat-ui/src/native-test-stubs.tsx` | keep | 4 | 100 | keep | - |
| 0 | `packages/chat-ui/src/page-icon.ts` | ready | 18 | 100 | napi-rs | - |
| 0 | `packages/chat-ui/src/markdown-link-prompt.tsx` | keep | 64 | 92 | keep | Callback-shaped APIs (3); Async and promises (1) |
| 0 | `packages/chat-ui/src/live-preview.ts` | ready | 15 | 91 | napi-rs | Regex features the `regex` crate lacks (2); URL and encoding APIs (1) |
| 1 | `packages/chat-ui/src/mermaid.ts` | ready | 123 | 78 | napi-rs | Regex features the `regex` crate lacks (8); String offsets and slicing (3) |
| 2 | `packages/chat-ui/src/mermaid.web.ts` | keep | 125 | 82 | keep | Async and promises (10); State outside the arguments (globals, environment) (5) |
| 4 | `packages/chat-ui/src/markdown-copy.tsx` | keep | 65 | 91 | keep | Callback-shaped APIs (8) |
| 4 | `packages/chat-ui/src/table-utils.ts` | ready | 202 | 74 | napi-rs | Regex features the `regex` crate lacks (4); String offsets and slicing (2) |
| 5 | `packages/chat-ui/src/markdown.ts` | keep | 509 | 15 | keep | String offsets and slicing (21); Regex features the `regex` crate lacks (5) |
| 6 | `packages/chat-ui/src/native/` | keep | 1272 | 26 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 7 | `packages/chat-ui/src/markdown.native.tsx` | keep | 75 | 83 | keep | Regex features the `regex` crate lacks (1); Callback-shaped APIs (1) |
| 8 | `packages/chat-ui/src/page-state.ts` | keep | 52 | 100 | keep | Insertion-ordered maps and object keys (1); Callback-shaped APIs (1) |
| 8 | `packages/chat-ui/src/hooks.ts` | keep | 25 | 91 | keep | Callback-shaped APIs (1); Clock and random numbers (2) |
| 9 | `packages/chat-ui/src/use-compatible-model-discovery.ts` | keep | 54 | 100 | keep | Callback-shaped APIs (3); JSON round-trips (1) |
| 14 | `packages/chat-ui/src/markdown-table.tsx` | keep | 595 | 75 | keep | String offsets and slicing (2); Callback-shaped APIs (3) |
| 15 | `packages/chat-ui/src/markdown.web.tsx` | keep | 888 | 25 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (1) |

### 24. @rakazo/mobile (`apps/mobile`, node, 383 test files, uses @rakazo/chat-ui, @rakazo/contracts, @rakazo/core, @rakazo/i18n, @rakazo/logging, @rakazo/ui-tokens)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `apps/mobile/lib/usage/` | ready | 6 | 100 | napi-rs | Date parsing (1); Number semantics (1) |
| 0 | `apps/mobile/metro-resolver.js` | caution | 12 | 100 | napi-rs | String offsets and slicing (1); Exceptions (1) |
| 0 | `apps/mobile/lib/dialogs/` | ready | 29 | 94 | napi-rs | Callback-shaped APIs (1) |
| 0 | `apps/mobile/metro-transformer.js` | blocked | 7 | 94 | napi-rs | Dynamic code (eval, code built at runtime, computed import) (1); State outside the arguments (globals, environment) (1) |
| 0 | `apps/mobile/plugins/` | ready | 562 | 77 | napi-rs | Regex features the `regex` crate lacks (1); Insertion-ordered maps and object keys (10) |
| 4 | `apps/mobile/lib/fonts/` | keep | 71 | 64 | keep | Regex features the `regex` crate lacks (1); Async and promises (16) |
| 8 | `apps/mobile/lib/cards/` | ready | 157 | 89 | napi-rs | Regexes built at runtime (1); Intl and locale-aware strings (1) |
| 8 | `apps/mobile/lib/preferences/` | ready | 134 | 70 | napi-rs | Async and promises (17); Callback-shaped APIs (9) |
| 9 | `apps/mobile/lib/integrations/` | ready | 192 | 70 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 9 | `apps/mobile/lib/thread/scroll/` | keep | 570 | 67 | keep | Callback-shaped APIs (5); Dynamic typing (2) |
| 9 | `apps/mobile/lib/vault/` | keep | 358 | 62 | keep | Regex features the `regex` crate lacks (1); Insertion-ordered maps and object keys (4) |
| 9 | `apps/mobile/components/thread/header/` | keep | 563 | 53 | keep | String offsets and slicing (1); Callback-shaped APIs (7) |
| 9 | `apps/mobile/components/composer/` | keep | 1505 | 16 | keep | String offsets and slicing (5); Intl and locale-aware strings (2) |
| 9 | `apps/mobile/components/models/` | keep | 1694 | 2 | keep | String offsets and slicing (3); Intl and locale-aware strings (1) |
| 9 | `apps/mobile/components/bots/` | keep | 2166 | 0 | keep | String offsets and slicing (4); Callback-shaped APIs (13) |
| 9 | `apps/mobile/components/inbox/` | keep | 4075 | 0 | keep | String offsets and slicing (2); Date parsing (1) |
| 9 | `apps/mobile/components/integrations/` | keep | 1777 | 0 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 9 | `apps/mobile/components/media/` | keep | 30198 | 0 | keep | String offsets and slicing (94); Regex features the `regex` crate lacks (39) |
| 10 | `apps/mobile/index.ts` | ready | 7 | 92 | napi-rs | - |
| 10 | `apps/mobile/lib/board/` | keep | 270 | 82 | keep | Callback-shaped APIs (2) |
| 10 | `apps/mobile/components/vault/` | keep | 1245 | 37 | keep | Callback-shaped APIs (14); Async and promises (6) |
| 10 | `apps/mobile/components/messages/` | keep | 842 | 36 | keep | String offsets and slicing (1); Callback-shaped APIs (13) |
| 10 | `apps/mobile/components/calls/` | keep | 716 | 35 | keep | String offsets and slicing (2); Async and promises (5) |
| 10 | `apps/mobile/components/computers/` | keep | 779 | 34 | keep | String offsets and slicing (6); Async and promises (6) |
| 11 | `apps/mobile/components/cards/` | keep | 2099 | 6 | keep | Async and promises (20); Callback-shaped APIs (14) |
| 11 | `apps/mobile/app/(settings)/` | keep | 11153 | 0 | keep | String offsets and slicing (5); Intl and locale-aware strings (4) |
| 12 | `apps/mobile/components/routines/` | keep | 544 | 68 | keep | Callback-shaped APIs (9) |
| 12 | `apps/mobile/components/thread/` | keep | 4995 | 0 | keep | Intl and locale-aware strings (2); String offsets and slicing (1) |
| 13 | `apps/mobile/app/` | keep | 11447 | 0 | keep | String offsets and slicing (6); Intl and locale-aware strings (4) |

### 25. @rakazo/web (`apps/web`, node, 456 test files, uses @rakazo/api, @rakazo/adapters, @rakazo/chat-ui, @rakazo/contracts, @rakazo/core, @rakazo/db, @rakazo/i18n, @rakazo/logging, @rakazo/ui-tokens, @rakazo/ui-web)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `apps/web/public/` | ready | 19 | 100 | napi-rs | Exceptions (1) |
| 0 | `apps/web/src/zod-config.ts` | ready | 2 | 100 | napi-rs | - |
| 0 | `apps/web/src/pwa/` | ready | 187 | 64 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 9 | `apps/web/src/lib/bots/` | ready | 122 | 77 | napi-rs | Async and promises (5); State outside the arguments (globals, environment) (3) |
| 14 | `apps/web/src/components/ai/` | keep | 153 | 98 | keep | Callback-shaped APIs (1); Number semantics (3) |
| 14 | `apps/web/src/components/models/` | keep | 670 | 70 | keep | Callback-shaped APIs (12); Insertion-ordered maps and object keys (1) |
| 14 | `apps/web/src/lib/auth/` | keep | 5131 | 0 | keep | String offsets and slicing (11); Regex features the `regex` crate lacks (6) |
| 15 | `apps/web/src/monitoring-bootstrap.ts` | ready | 5 | 100 | napi-rs | - |
| 15 | `apps/web/src/lib/billing/` | caution | 30 | 99 | napi-rs | Async and promises (2); URL and encoding APIs (1) |
| 15 | `apps/web/src/pages/download/` | keep | 101 | 88 | keep | - |
| 15 | `apps/web/src/lib/spaces/` | keep | 131 | 83 | keep | String offsets and slicing (1); Async and promises (6) |
| 15 | `apps/web/src/lib/chat/` | ready | 220 | 81 | napi-rs | String offsets and slicing (2); Intl and locale-aware strings (1) |
| 15 | `apps/web/src/lib/integrations/` | keep | 230 | 77 | keep | Async and promises (23); Callback-shaped APIs (3) |
| 15 | `apps/web/src/lib/routines/` | keep | 194 | 77 | keep | Date parsing (6); String offsets and slicing (1) |
| 15 | `apps/web/src/lib/computers/` | ready | 247 | 63 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 15 | `apps/web/src/lib/` | keep | 288 | 62 | keep | Date parsing (3); Intl and locale-aware strings (2) |
| 15 | `apps/web/server/` | caution | 1785 | 0 | napi-rs | String offsets and slicing (15); Regex features the `regex` crate lacks (8) |
| 16 | `apps/web/src/lib/pages/` | keep | 583 | 44 | keep | String offsets and slicing (2); Callback-shaped APIs (10) |
| 16 | `apps/web/src/components/teach/` | keep | 806 | 43 | keep | String offsets and slicing (2); Date parsing (1) |
| 17 | `apps/web/src/pages/shell/computers/` | keep | 1537 | 27 | keep | Async and promises (39); Callback-shaped APIs (20) |
| 17 | `apps/web/src/components/` | keep | 56400 | 0 | keep | String offsets and slicing (68); Date parsing (66) |
| 18 | `apps/web/src/pages/onboarding/` | keep | 768 | 62 | keep | String offsets and slicing (1); Async and promises (9) |
| 18 | `apps/web/src/pages/` | keep | 1179 | 53 | keep | Async and promises (10); Callback-shaped APIs (1) |
| 19 | `apps/web/src/App.tsx` | keep | 423 | 80 | keep | Date parsing (1); Async and promises (1) |
| 20 | `apps/web/src/main.tsx` | keep | 90 | 90 | keep | - |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `@lingui/core` | 26 | ? | unknown |  |
| `@hono/node-server` | 8 | ? | unknown |  |
| `better-auth` | 8 | ? | unknown |  |
| `@orpc/server` | 7 | ? | unknown |  |
| `vitest` | 4 | ? | unknown |  |
| `@modelcontextprotocol/sdk` | 3 | ? | unknown |  |
| `@orpc/contract` | 3 | ? | unknown |  |
| `esbuild` | 3 | ? | unknown |  |
| `fflate` | 3 | ? | unknown |  |
| `sucrase` | 3 | ? | unknown |  |
| `@aws-sdk/client-s3` | 2 | ? | unknown |  |
| `croner` | 2 | ? | unknown |  |
| `electron` | 2 | ? | unknown |  |
| `expo-secure-store` | 2 | ? | unknown |  |
| `tldts` | 2 | ? | unknown |  |
| `@alicloud/appstream-center20210218` | 1 | ? | unknown |  |
| `@alicloud/ecd20200930` | 1 | ? | unknown |  |
| `@alicloud/openapi-core` | 1 | ? | unknown |  |
| `@aws-sdk/client-kms` | 1 | ? | unknown |  |
| `@axiomhq/js` | 1 | ? | unknown |  |
| `@azure/identity` | 1 | ? | unknown |  |
| `@azure/storage-blob` | 1 | ? | unknown |  |
| `@better-auth/api-key` | 1 | ? | unknown |  |
| `@better-auth/expo` | 1 | ? | unknown |  |
| `@better-auth/passkey` | 1 | ? | unknown |  |
| `@better-auth/scim` | 1 | ? | unknown |  |
| `@boatdev/sdk` | 1 | ? | unknown |  |
| `@boxd-sh/sdk` | 1 | ? | unknown |  |
| `@chat-adapter/shared` | 1 | ? | unknown |  |
| `@chat-adapter/slack` | 1 | ? | unknown |  |
| `@chat-adapter/state-memory` | 1 | ? | unknown |  |
| `@chat-adapter/teams` | 1 | ? | unknown |  |
| `@chat-adapter/telegram` | 1 | ? | unknown |  |
| `@chat-adapter/whatsapp` | 1 | ? | unknown |  |
| `@composio/core` | 1 | ? | unknown |  |
| `@darabonba/typescript` | 1 | ? | unknown |  |
| `@daytona/sdk` | 1 | ? | unknown |  |
| `@e2b/desktop` | 1 | ? | unknown |  |
| `@earendil-works/pi-agent-core` | 1 | ? | unknown |  |
| `@earendil-works/pi-ai` | 1 | ? | unknown |  |
| `@insforge/instabox-sdk` | 1 | ? | unknown |  |
| `@kubernetes/client-node` | 1 | ? | unknown |  |
| `@larksuiteoapi/node-sdk` | 1 | ? | unknown |  |
| `@lingui/message-utils` | 1 | ? | unknown |  |
| `@lingui/metro-transformer` | 1 | ? | unknown |  |
| `@mozilla/readability` | 1 | ? | unknown |  |
| `@observablehq/plot` | 1 | ? | unknown |  |
| `@opentelemetry/api` | 1 | ? | unknown |  |
| `@opentelemetry/exporter-trace-otlp-http` | 1 | ? | unknown |  |
| `@opentelemetry/resources` | 1 | ? | unknown |  |
| `@opentelemetry/sdk-trace` | 1 | ? | unknown |  |
| `@photon-ai/chat-adapter-imessage` | 1 | ? | unknown |  |
| `@playwright/test` | 1 | ? | unknown |  |
| `@prisma/adapter-pg` | 1 | ? | unknown |  |
| `@sentry/electron` | 1 | ? | unknown |  |
| `@sentry/node` | 1 | ? | unknown |  |
| `@stripe/link-sdk` | 1 | ? | unknown |  |
| `@tanstack/query-core` | 1 | ? | unknown |  |
| `@testcontainers/postgresql` | 1 | ? | unknown |  |
| `@vercel/functions` | 1 | ? | unknown |  |
| `chat` | 1 | ? | unknown |  |
| `chat-adapter-sendblue` | 1 | ? | unknown |  |
| `clsx` | 1 | ? | unknown |  |
| `d3-dsv` | 1 | ? | unknown |  |
| `dockerode` | 1 | ? | unknown |  |
| `electron-updater` | 1 | ? | unknown |  |
| `expo` | 1 | ? | unknown |  |
| `expo-application` | 1 | ? | unknown |  |
| `expo-router` | 1 | ? | unknown |  |
| `expo-web-browser` | 1 | ? | unknown |  |
| `fast-check` | 1 | ? | unknown |  |
| `graphile-worker` | 1 | ? | unknown |  |
| `hast-util-to-text` | 1 | ? | unknown |  |
| `jsdom` | 1 | ? | unknown |  |
| `jsonrepair` | 1 | ? | unknown |  |
| `koffi` | 1 | ? | unknown |  |
| `mailauth` | 1 | ? | unknown |  |
| `mdast-util-to-hast` | 1 | ? | unknown |  |
| `mermaid` | 1 | ? | unknown |  |
| `mppx` | 1 | ? | unknown |  |
| `nodemailer` | 1 | ? | unknown |  |
| `novita-sandbox` | 1 | ? | unknown |  |
| `pngjs` | 1 | ? | unknown |  |
| `postal-mime` | 1 | ? | unknown |  |
| `posthog-js` | 1 | ? | unknown |  |
| `railway` | 1 | ? | unknown |  |
| `remark-gfm` | 1 | ? | unknown |  |
| `remark-parse` | 1 | ? | unknown |  |
| `shell-quote` | 1 | ? | unknown |  |
| `tailwind-merge` | 1 | ? | unknown |  |
| `typebox` | 1 | ? | unknown |  |
| `unicode-segmenter` | 1 | ? | unknown |  |
| `unified` | 1 | ? | unknown |  |
| `zod` | 27 | serde, garde | partial | Schemas become types plus validation; error messages will differ. |
| `hono` | 7 | axum | partial | Middleware ports by hand. |
| `yaml` | 5 | saphyr, serde_yaml_ng | partial | Parsing is covered. No crate rewrites YAML while keeping comments and layout. |
| `pg` | 3 | tokio-postgres, sqlx | good |  |
| `dotenv` | 2 | dotenvy | good |  |
| `sharp` | 2 | image | good |  |
| `json5` | 1 | json5 | good |  |
| `undici` | 1 | reqwest | good |  |
| `ws` | 1 | tokio-tungstenite | good |  |

## Blocked

- `apps/mobile/metro-transformer.js`: Uses dynamic code (eval, code built at runtime or computed imports).
- `scripts/checks/`: Uses dynamic code (eval, code built at runtime or computed imports).
- `scripts/exploratory-qa/`: Uses dynamic code (eval, code built at runtime or computed imports).

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic code (eval, code built at runtime, computed import)** (High): eval, code built and run at runtime, and computed imports have no Rust equivalent. Keep this part in the original language or replace it with an explicit registry.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **Intl and locale-aware strings** (High): `Intl.Segmenter`, `Intl.Collator`, `normalize` and the `toLocale*` methods run on the engine's ICU data. ICU4X (`icu_segmenter`, `icu_collator`, `icu_normalizer`) covers them, but engines still differ at the edges: V8 splits a katakana compound such as "ドラゴンクエスト" with its CJK dictionary where ICU4X keeps it whole. Record CJK, Thai and accented inputs, and list a difference you accept in `known-diffs.jsonl`.
- **Date parsing** (High): `Date.parse` and `new Date(string)` accept implementation-defined formats: V8 takes `Wed, 25 Nov 2026 10:00:00 GMT`, `May 1, 21` and `Wed Sep 1 2021 08:43:51 (Coordinated Universal Time)`, rolls `2026-02-30` over to 2 March, and reads a date-time without a zone in local time. No crate parses the same set. Port the formats the data really holds, and test them with a generator of date strings, not only the recorded cases: dates inside other encodings rarely come out of `record` or `fuzz`.
- **URL and encoding APIs** (Medium): `new URL` and `URLSearchParams` follow the WHATWG URL standard: the `url` crate does too (`host` with a default port dropped, IDNA to Punycode, `query_pairs` for `searchParams`). `atob` validates its input before decoding, `TextDecoder` replaces bad UTF-8 and drops a leading BOM, `btoa` takes Latin-1: port each exactly, and record malformed inputs.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.

## Whole app

Shape: **server**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| `apps/desktop/src/main/auth/browser-auth.ts` | server | `createServer(` at apps/desktop/src/main/auth/browser-auth.ts:63 |
| `apps/desktop/src/main/this-computer/local-stack.ts` | server | `createServer(` at apps/desktop/src/main/this-computer/local-stack.ts:40 |
| `apps/mobile/lib/calls/call-deps.ts` | server | `.listen(` at apps/mobile/lib/calls/call-deps.ts:140 |
| `apps/mobile/lib/composer/composer-dictation.ts` | server | `.listen(` at apps/mobile/lib/composer/composer-dictation.ts:240 |
| `apps/web/server/standalone-server.ts` | server | `createServer(` at apps/web/server/standalone-server.ts:176 |
| `apps/web/src/lib/calls/call-session.ts` | server | `.listen(` at apps/web/src/lib/calls/call-session.ts:620 |
| `apps/web/src/lib/platform/client-update.ts` | server | `.listen(` at apps/web/src/lib/platform/client-update.ts:197 |
| `apps/web/src/pages/shell/composer/hold-to-talk.tsx` | server | `.listen(` at apps/web/src/pages/shell/composer/hold-to-talk.tsx:87 |
| `infra/ai-gateway/server.mjs` | server | `createServer(` at infra/ai-gateway/server.mjs:219 |
| `infra/devtools/server.mjs` | server | `createServer(` at infra/devtools/server.mjs:83 |
| `infra/devtools/src/proc.mjs` | server | `createServer(` at infra/devtools/src/proc.mjs:48 |
| `packages/adapters/src/computers/host/host-computer-server.ts` | server | `createServer(` at packages/adapters/src/computers/host/host-computer-server.ts:20 |
| `packages/adapters/src/mcp/mcp-emulator.ts` | server | `createServer(` at packages/adapters/src/mcp/mcp-emulator.ts:15 |
| `packages/adapters/src/providers/computer/docker/docker-sandbox.test-support.ts` | server | `createServer(` at packages/adapters/src/providers/computer/docker/docker-sandbox.test-support.ts:12 |
| `packages/adapters/src/providers/computer/fake/fake-screen.ts` | server | `createServer(` at packages/adapters/src/providers/computer/fake/fake-screen.ts:58 |
| `packages/adapters/src/providers/computer/fake/fake-terminal.ts` | server | `createServer(` at packages/adapters/src/providers/computer/fake/fake-terminal.ts:58 |
| `packages/adapters/src/runtime/acp/acp-tool-server.ts` | server | `createServer(` at packages/adapters/src/runtime/acp/acp-tool-server.ts:51 |
| `packages/core/src/node/terminal-server.ts` | server | `.listen(` at packages/core/src/node/terminal-server.ts:118 |
| `packages/testkit/src/apps/mcp-host.ts` | server | `createServer(` at packages/testkit/src/apps/mcp-host.ts:40 |
| `packages/testkit/src/cli/topology.ts` | server | `createServer(` at packages/testkit/src/cli/topology.ts:409 |
| `packages/testkit/src/computers/computer-replay-fixture.ts` | server | `HTTPServer(` at packages/testkit/src/computers/computer-replay-fixture.ts:152 |
| `packages/testkit/src/flows/connect-mcp.ts` | server | `createServer(` at packages/testkit/src/flows/connect-mcp.ts:75 |
| `packages/testkit/src/model-emulator.ts` | server | `createServer(` at packages/testkit/src/model-emulator.ts:69 |
| `packages/testkit/src/performance/delay-proxy.ts` | server | `createServer(` at packages/testkit/src/performance/delay-proxy.ts:18 |
| `packages/testkit/src/screenshots/ios-app-screenshots.ts` | server | `createServer(` at packages/testkit/src/screenshots/ios-app-screenshots.ts:310 |
| `packages/testkit/src/screenshots/mobile-screenshots.ts` | server | `createServer(` at packages/testkit/src/screenshots/mobile-screenshots.ts:227 |
| `scripts/agent-import-defaults.mjs` | cli | `#!/usr/bin/env node` at scripts/agent-import-defaults.mjs:1 |
| `scripts/build-server-bundle.mjs` | cli | `#!/usr/bin/env node` at scripts/build-server-bundle.mjs:1 |
| `scripts/build-server.mjs` | cli | `#!/usr/bin/env node` at scripts/build-server.mjs:1 |
| `scripts/dev-watch.mjs` | cli | `#!/usr/bin/env node` at scripts/dev-watch.mjs:1 |
| `scripts/dev.mjs` | server | `createServer(` at scripts/dev.mjs:105 |
| `scripts/exploratory-qa/explore.mjs` | cli | `#!/usr/bin/env node` at scripts/exploratory-qa/explore.mjs:1 |
| `scripts/exploratory-qa/file-issues.mjs` | cli | `#!/usr/bin/env node` at scripts/exploratory-qa/file-issues.mjs:1 |
| `scripts/wuying-web-sdk.mjs` | cli | `#!/usr/bin/env node` at scripts/wuying-web-sdk.mjs:1 |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `tsx` | yes | 0 | - | none | Loads TS/JS config or plugins at runtime. Keep loading in JS and pass data to Rust. |
| `vite` | yes | 0 | - | none | Dev server or UI framework: keep in JS. |
| `@lingui/core` | yes | 48 | ? | unknown |  |
| `@lingui/react` | yes | 27 | ? | unknown |  |
| `react-native` | yes | 20 | ? | unknown |  |
| `@tanstack/react-query` | yes | 15 | ? | unknown |  |
| `expo-router` | yes | 14 | ? | unknown |  |
| `@expo/ui` | yes | 13 | ? | unknown |  |
| `better-auth` | yes | 9 | ? | unknown |  |
| `react-native-reanimated` | yes | 9 | ? | unknown |  |
| `react-native-safe-area-context` | yes | 9 | ? | unknown |  |
| `@hono/node-server` | yes | 8 | ? | unknown |  |
| `expo-clipboard` | yes | 8 | ? | unknown |  |
| `lucide-react` | yes | 8 | ? | unknown |  |
| `react-email` | yes | 8 | ? | unknown |  |
| `@orpc/server` | yes | 7 | ? | unknown |  |
| `react-native-svg` | yes | 7 | ? | unknown |  |
| `react-router-dom` | yes | 7 | ? | unknown |  |
| `react-native-keyboard-controller` | yes | 5 | ? | unknown |  |
| `vitest` | no | 5 | ? | unknown |  |
| `expo-secure-store` | yes | 4 | ? | unknown |  |
| `react-dom` | yes | 4 | ? | unknown |  |
| `@modelcontextprotocol/sdk` | yes | 3 | ? | unknown |  |
| `@orpc/contract` | yes | 3 | ? | unknown |  |
| `esbuild` | yes | 3 | ? | unknown |  |
| `expo` | yes | 3 | ? | unknown |  |
| `expo-web-browser` | yes | 3 | ? | unknown |  |
| `fflate` | yes | 3 | ? | unknown |  |
| `react-native-gesture-handler` | yes | 3 | ? | unknown |  |
| `react-native-webview` | yes | 3 | ? | unknown |  |
| `react-native-worklets` | yes | 3 | ? | unknown |  |
| `remark-gfm` | yes | 3 | ? | unknown |  |
| `remark-parse` | yes | 3 | ? | unknown |  |
| `sucrase` | yes | 3 | ? | unknown |  |
| `unified` | yes | 3 | ? | unknown |  |
| `@aws-sdk/client-s3` | yes | 2 | ? | unknown |  |
| `@better-auth/passkey` | yes | 2 | ? | unknown |  |
| `@orpc/client` | yes | 2 | ? | unknown |  |
| `@react-native-vector-icons/ionicons` | yes | 2 | ? | unknown |  |
| `@react-three/drei` | no | 2 | ? | unknown |  |
| `@react-three/fiber` | no | 2 | ? | unknown |  |
| `@ronradtke/react-native-markdown-display` | yes | 2 | ? | unknown |  |
| `class-variance-authority` | yes | 2 | ? | unknown |  |
| `croner` | yes | 2 | ? | unknown |  |
| `electron` | no | 2 | ? | unknown |  |
| `expo-application` | yes | 2 | ? | unknown |  |
| `expo-audio` | yes | 2 | ? | unknown |  |
| `expo-document-picker` | yes | 2 | ? | unknown |  |
| `expo-file-system` | yes | 2 | ? | unknown |  |
| `expo-notifications` | yes | 2 | ? | unknown |  |
| `expo-speech` | yes | 2 | ? | unknown |  |
| `expo-splash-screen` | yes | 2 | ? | unknown |  |
| `expo-updates` | yes | 2 | ? | unknown |  |
| `mermaid` | yes | 2 | ? | unknown |  |
| `tldts` | yes | 2 | ? | unknown |  |
| `@alicloud/appstream-center20210218` | yes | 1 | ? | unknown |  |
| `@alicloud/ecd20200930` | yes | 1 | ? | unknown |  |
| `@alicloud/openapi-core` | yes | 1 | ? | unknown |  |
| `@aws-sdk/client-kms` | yes | 1 | ? | unknown |  |
| `@axiomhq/js` | yes | 1 | ? | unknown |  |
| `@azure/identity` | yes | 1 | ? | unknown |  |
| `@azure/storage-blob` | yes | 1 | ? | unknown |  |
| `@base-ui/react` | yes | 1 | ? | unknown |  |
| `@better-auth/api-key` | yes | 1 | ? | unknown |  |
| `@better-auth/expo` | yes | 1 | ? | unknown |  |
| `@better-auth/scim` | yes | 1 | ? | unknown |  |
| `@boatdev/sdk` | yes | 1 | ? | unknown |  |
| `@boxd-sh/sdk` | yes | 1 | ? | unknown |  |
| `@chat-adapter/shared` | yes | 1 | ? | unknown |  |
| `@chat-adapter/slack` | yes | 1 | ? | unknown |  |
| `@chat-adapter/state-memory` | yes | 1 | ? | unknown |  |
| `@chat-adapter/teams` | yes | 1 | ? | unknown |  |
| `@chat-adapter/telegram` | yes | 1 | ? | unknown |  |
| `@chat-adapter/whatsapp` | yes | 1 | ? | unknown |  |
| `@composio/core` | yes | 1 | ? | unknown |  |
| `@darabonba/typescript` | yes | 1 | ? | unknown |  |
| `@daytona/sdk` | yes | 1 | ? | unknown |  |
| `@e2b/desktop` | yes | 1 | ? | unknown |  |
| `@earendil-works/pi-agent-core` | yes | 1 | ? | unknown |  |
| `@earendil-works/pi-ai` | yes | 1 | ? | unknown |  |
| `@insforge/instabox-sdk` | yes | 1 | ? | unknown |  |
| `@kubernetes/client-node` | yes | 1 | ? | unknown |  |
| `@larksuiteoapi/node-sdk` | yes | 1 | ? | unknown |  |
| `@lingui/message-utils` | yes | 1 | ? | unknown |  |
| `@lingui/metro-transformer` | no | 1 | ? | unknown |  |
| `@mozilla/readability` | yes | 1 | ? | unknown |  |
| `@observablehq/plot` | yes | 1 | ? | unknown |  |
| `@opentelemetry/api` | yes | 1 | ? | unknown |  |
| `@opentelemetry/exporter-trace-otlp-http` | yes | 1 | ? | unknown |  |
| `@opentelemetry/resources` | yes | 1 | ? | unknown |  |
| `@opentelemetry/sdk-trace` | yes | 1 | ? | unknown |  |
| `@orpc/tanstack-query` | yes | 1 | ? | unknown |  |
| `@photon-ai/chat-adapter-imessage` | yes | 1 | ? | unknown |  |
| `@playwright/test` | no | 1 | ? | unknown |  |
| `@prisma/adapter-pg` | yes | 1 | ? | unknown |  |
| `@react-native-vector-icons/material-design-icons` | yes | 1 | ? | unknown |  |
| `@sentry/electron` | yes | 1 | ? | unknown |  |
| `@sentry/node` | yes | 1 | ? | unknown |  |
| `@sentry/react` | yes | 1 | ? | unknown |  |
| `@sentry/react-native` | yes | 1 | ? | unknown |  |
| `@simplewebauthn/browser` | yes | 1 | ? | unknown |  |
| `@stripe/link-sdk` | yes | 1 | ? | unknown |  |
| `@tanstack/query-core` | yes | 1 | ? | unknown |  |
| `@testcontainers/postgresql` | yes | 1 | ? | unknown |  |
| `@vercel/functions` | yes | 1 | ? | unknown |  |
| `chat` | yes | 1 | ? | unknown |  |
| `chat-adapter-sendblue` | yes | 1 | ? | unknown |  |
| `clsx` | yes | 1 | ? | unknown |  |
| `cmdk` | yes | 1 | ? | unknown |  |
| `d3-dsv` | yes | 1 | ? | unknown |  |
| `dockerode` | yes | 1 | ? | unknown |  |
| `electron-updater` | yes | 1 | ? | unknown |  |
| `expo-apple-authentication` | yes | 1 | ? | unknown |  |
| `expo-calendar` | yes | 1 | ? | unknown |  |
| `expo-constants` | yes | 1 | ? | unknown |  |
| `expo-font` | yes | 1 | ? | unknown |  |
| `expo-haptics` | yes | 1 | ? | unknown |  |
| `expo-image-manipulator` | yes | 1 | ? | unknown |  |
| `expo-image-picker` | yes | 1 | ? | unknown |  |
| `expo-keep-awake` | yes | 1 | ? | unknown |  |
| `expo-localization` | yes | 1 | ? | unknown |  |
| `expo-media-library` | yes | 1 | ? | unknown |  |
| `expo-modules-core` | yes | 1 | ? | unknown |  |
| `expo-sharing` | yes | 1 | ? | unknown |  |
| `expo-speech-recognition` | yes | 1 | ? | unknown |  |
| `expo-status-bar` | yes | 1 | ? | unknown |  |
| `expo-store-review` | yes | 1 | ? | unknown |  |
| `expo-symbols` | yes | 1 | ? | unknown |  |
| `expo-video` | yes | 1 | ? | unknown |  |
| `fast-check` | no | 1 | ? | unknown |  |
| `graphile-worker` | yes | 1 | ? | unknown |  |
| `hast-util-to-text` | yes | 1 | ? | unknown |  |
| `input-otp` | yes | 1 | ? | unknown |  |
| `jsdom` | yes | 1 | ? | unknown |  |
| `jsonrepair` | yes | 1 | ? | unknown |  |
| `koffi` | yes | 1 | ? | unknown |  |
| `linkify-it` | yes | 1 | ? | unknown |  |
| `mailauth` | yes | 1 | ? | unknown |  |
| `mdast-util-to-hast` | yes | 1 | ? | unknown |  |
| `mppx` | yes | 1 | ? | unknown |  |
| `next` | yes | 1 | ? | unknown |  |
| `nodemailer` | yes | 1 | ? | unknown |  |
| `novita-sandbox` | yes | 1 | ? | unknown |  |
| `pngjs` | yes | 1 | ? | unknown |  |
| `postal-mime` | yes | 1 | ? | unknown |  |
| `posthog-js` | yes | 1 | ? | unknown |  |
| `prism-react-renderer` | yes | 1 | ? | unknown |  |
| `railway` | yes | 1 | ? | unknown |  |
| `react-markdown` | yes | 1 | ? | unknown |  |
| `react-native-enriched-markdown` | yes | 1 | ? | unknown |  |
| `react-native-passkeys` | yes | 1 | ? | unknown |  |
| `react-native-screens` | yes | 1 | ? | unknown |  |
| `remark-breaks` | yes | 1 | ? | unknown |  |
| `shell-quote` | no | 1 | ? | unknown |  |
| `sonner` | yes | 1 | ? | unknown |  |
| `tailwind-merge` | yes | 1 | ? | unknown |  |
| `typebox` | yes | 1 | ? | unknown |  |
| `unicode-segmenter` | yes | 1 | ? | unknown |  |
| `@astrojs/markdown-satteri` | yes | 0 | ? | unknown |  |
| `@astrojs/react` | yes | 0 | ? | unknown |  |
| `@astrojs/sitemap` | yes | 0 | ? | unknown |  |
| `@babel/core` | yes | 0 | ? | unknown |  |
| `@earendil-works/pi-telemetry` | yes | 0 | ? | unknown |  |
| `@expo/metro-runtime` | yes | 0 | ? | unknown |  |
| `@gsap/react` | yes | 0 | ? | unknown |  |
| `@hookform/resolvers` | yes | 0 | ? | unknown |  |
| `@libsql/client` | yes | 0 | ? | unknown |  |
| `@lingui/babel-plugin-lingui-macro` | yes | 0 | ? | unknown |  |
| `@lingui/conf` | yes | 0 | ? | unknown |  |
| `@lingui/format-po` | yes | 0 | ? | unknown |  |
| `@lingui/vite-plugin` | yes | 0 | ? | unknown |  |
| `@rolldown/plugin-babel` | yes | 0 | ? | unknown |  |
| `@supabase/ssr` | yes | 0 | ? | unknown |  |
| `@supabase/supabase-js` | yes | 0 | ? | unknown |  |
| `@tailwindcss/vite` | yes | 0 | ? | unknown |  |
| `@vitejs/plugin-react` | yes | 0 | ? | unknown |  |
| `astro` | yes | 0 | ? | unknown |  |
| `chrome-launcher` | yes | 0 | ? | unknown |  |
| `expo-linking` | yes | 0 | ? | unknown |  |
| `gsap` | yes | 0 | ? | unknown |  |
| `lighthouse` | yes | 0 | ? | unknown |  |
| `motion` | yes | 0 | ? | unknown |  |
| `pa11y` | yes | 0 | ? | unknown |  |
| `prisma` | yes | 0 | ? | unknown |  |
| `radix-ui` | yes | 0 | ? | unknown |  |
| `react` | yes | 0 | ? | unknown |  |
| `react-hook-form` | yes | 0 | ? | unknown |  |
| `react-native-web` | yes | 0 | ? | unknown |  |
| `react-router` | yes | 0 | ? | unknown |  |
| `recharts` | yes | 0 | ? | unknown |  |
| `sendblue` | yes | 0 | ? | unknown |  |
| `tailwind-variants` | yes | 0 | ? | unknown |  |
| `tailwindcss` | yes | 0 | ? | unknown |  |
| `tw-animate-css` | yes | 0 | ? | unknown |  |
| `zod` | yes | 28 | serde, garde | partial | Schemas become types plus validation; error messages will differ. |
| `hono` | yes | 7 | axum | partial | Middleware ports by hand. |
| `yaml` | yes | 5 | saphyr, serde_yaml_ng | partial | Parsing is covered. No crate rewrites YAML while keeping comments and layout. |
| `@prisma/client` (also `drizzle-orm`) | yes | 0 | sqlx, diesel, sea-orm | partial | an ORM's dynamic queries need redesign |
| `date-fns` | yes | 0 | jiff | partial | Format tokens, lenient non-ISO parsing, locales and (moment, dayjs) mutability differ from jiff: port the calls you use and test them. |
| `playwright-core` | yes | 0 | chromiumoxide | partial | drives Chrome over CDP; the page API differs |
| `pg` | yes | 3 | tokio-postgres, sqlx | good |  |
| `dotenv` | yes | 2 | dotenvy | good |  |
| `sharp` | yes | 2 | image | good |  |
| `json5` | yes | 1 | json5 | good |  |
| `undici` | yes | 1 | reqwest | good |  |
| `ws` | yes | 1 | tokio-tungstenite | good |  |

### Pieces, in port order

- wave 0: `apps/cli/src/config.ts` (34 lines)
- wave 0: `apps/cli/src/sse.ts` (24 lines)
- wave 0: `apps/desktop/src/main/locales/` (3581 lines)
- wave 0: `apps/desktop/src/preload/` (117 lines)
- wave 0: `apps/desktop/src/setup-renderer/` (473 lines)
- wave 0: `apps/mobile/lib/dialogs/` (29 lines)
- wave 0: `apps/mobile/lib/usage/` (6 lines)
- wave 0: `apps/mobile/metro-resolver.js` (12 lines)
- wave 0: `apps/mobile/metro-transformer.js` (7 lines)
- wave 0: `apps/mobile/plugins/` (562 lines)
- wave 0: `apps/web/public/` (19 lines)
- wave 0: `apps/web/src/pwa/` (187 lines)
- wave 0: `apps/web/src/zod-config.ts` (2 lines)
- wave 0: `apps/www/scripts/` (67 lines)
- wave 0: `apps/www/src/brand.ts` (33 lines)
- wave 0: `apps/www/src/docs-callouts.ts` (71 lines)
- wave 0: `apps/www/src/docs.ts` (95 lines)
- wave 0: `apps/www/src/marketing-content.stub.ts` (1 line)
- wave 0: `apps/www/src/site.ts` (28 lines)
- wave 0: `apps/www/src/subscription-faq.ts` (5 lines)
- wave 0: `apps/www/www-port.mjs` (8 lines)
- wave 0: `infra/ai-gateway/` (204 lines)
- wave 0: `infra/compose/` (60 lines)
- wave 0: `infra/devtools/src/proc.mjs` (89 lines)
- wave 0: `infra/devtools/src/store.mjs` (65 lines)
- wave 0: `infra/devtools/templates/expo-app/` (47 lines)
- wave 0: `infra/railway/` (41 lines)
- wave 0: `infra/sandboxes/computer/` (837 lines)
- wave 0: `infra/sandboxes/supervisor/src/computer-gpu.ts` (77 lines)
- wave 0: `infra/sandboxes/supervisor/src/computer-locale.ts` (44 lines)
- wave 0: `infra/sandboxes/supervisor/src/egress-probe.ts` (115 lines)
- wave 0: `infra/sandboxes/supervisor/src/home-ownership.ts` (226 lines)
- wave 0: `packages/adapter-kit/src/billing-errors.ts` (28 lines)
- wave 0: `packages/adapter-kit/src/cloud-agents.ts` (21 lines)
- wave 0: `packages/adapter-kit/src/email-errors.ts` (6 lines)
- wave 0: `packages/adapter-kit/src/ingress.ts` (13 lines)
- wave 0: `packages/adapter-kit/src/partner-program.ts` (15 lines)
- wave 0: `packages/adapter-kit/src/registry.ts` (36 lines)
- wave 0: `packages/adapter-kit/src/secret-errors.ts` (17 lines)
- wave 0: `packages/adapters/src/providers/computer/wuying/wuying-screen/` (73 lines)
- wave 0: `packages/adapters/src/providers/meeting-link/google-meet/` (9 lines)
- wave 0: `packages/adapters/src/providers/meeting-link/microsoft-teams/` (19 lines)
- wave 0: `packages/adapters/src/providers/meeting-link/zoom/` (9 lines)
- wave 0: `packages/auth/src/account-export-token.ts` (26 lines)
- wave 0: `packages/auth/src/apple-client-secret.ts` (89 lines)
- wave 0: `packages/auth/src/locales/` (952 lines)
- wave 0: `packages/auth/src/passkey.ts` (38 lines)
- wave 0: `packages/auth/src/social-callback-protection.ts` (62 lines)
- wave 0: `packages/chat-ui/src/live-preview.ts` (15 lines)
- wave 0: `packages/chat-ui/src/page-icon.ts` (18 lines)
- wave 0: `packages/contracts/src/experiments.ts` (2 lines)
- wave 0: `packages/contracts/src/ids.ts` (38 lines)
- wave 0: `packages/contracts/src/labs.ts` (23 lines)
- wave 0: `packages/contracts/src/meetings/` (131 lines)
- wave 0: `packages/contracts/src/personal-calendar/` (165 lines)
- wave 0: `packages/contracts/src/settings-scope.ts` (6 lines)
- wave 0: `packages/contracts/src/testing/` (13 lines)
- wave 0: `packages/contracts/src/text/` (87 lines)
- wave 0: `packages/contracts/src/web-projects/` (143 lines)
- wave 0: `packages/core/src/deployment/` (602 lines)
- wave 0: `packages/i18n/src/bot-removal.ts` (23 lines)
- wave 0: `packages/i18n/src/computer-preview.ts` (15 lines)
- wave 0: `packages/logging/src/ids.ts` (35 lines)
- wave 0: `packages/logging/src/redaction.ts` (254 lines)
- wave 0: `packages/logging/src/reported-errors.ts` (13 lines)
- wave 0: `packages/logging/src/types.ts` (54 lines)
- wave 0: `packages/page-kit/src/compile.ts` (30 lines)
- wave 0: `packages/page-kit/src/components.ts` (99 lines)
- wave 0: `packages/page-kit/src/icon-names.ts` (169 lines)
- wave 0: `packages/page-kit/src/kit/locales/` (1177 lines)
- wave 0: `packages/page-kit/src/runtime-build.ts` (21 lines)
- wave 0: `packages/testkit/src/infra/` (22 lines)
- wave 0: `packages/testkit/src/lingui-core-macro.ts` (112 lines)
- wave 0: `packages/testkit/src/model-connection-fixture.ts` (28 lines)
- wave 0: `packages/testkit/src/pin-secret-store.ts` (6 lines)
- wave 0: `packages/ui-tokens/src/index.ts` (482 lines)
- wave 0: `scripts/checks/` (356 lines)
- wave 0: `scripts/exploratory-qa/` (621 lines)
- wave 0: `scripts/release/` (173 lines)
- wave 1: `apps/www/src/demo.ts`, `apps/www/src/i18n/`, `apps/www/src/marketing-site.ts`, tangled: one piece (8344 lines)
- wave 1: `apps/www/src/docs-links.ts` (18 lines)
- wave 1: `infra/devtools/src/public-url.mjs` (15 lines)
- wave 1: `infra/devtools/src/social.mjs` (626 lines)
- wave 1: `packages/chat-ui/src/mermaid.ts` (123 lines)
- wave 1: `packages/contracts/src/runs/` (140 lines)
- wave 1: `packages/core/src/web-projects/` (2013 lines)
- wave 1: `packages/logging/src/bounded-event.ts` (74 lines)
- wave 1: `packages/logging/src/context.ts` (18 lines)
- wave 1: `packages/logging/src/monitoring.ts` (282 lines)
- wave 1: `packages/logging/src/serialize-error.ts` (54 lines)
- wave 1: `packages/logging/src/sink-guard.ts` (65 lines)
- wave 1: `packages/logging/src/test-sink.ts` (13 lines)
- wave 1: `packages/page-kit/src/guide.ts` (138 lines)
- wave 1: `packages/page-kit/src/shadow.ts` (44 lines)
- wave 1: `packages/testkit/src/lingui-react-macro.ts` (5 lines)
- wave 1: `packages/ui-tokens/scripts/` (79 lines)
- wave 1: `packages/ui-tokens/src/generate-css.ts` (4 lines)
- wave 1: `scripts/checks/ratchets/` (789 lines)
- wave 2: `apps/www/src/agent-content.ts` (146 lines)
- wave 2: `apps/www/src/sitemap.ts` (14 lines)
- wave 2: `infra/devtools/src/projects.mjs` (179 lines)
- wave 2: `packages/contracts/src/account/`, `packages/contracts/src/artifacts/`, `packages/contracts/src/billing/`, `packages/contracts/src/bot-access/`, `packages/contracts/src/bots/`, `packages/contracts/src/clients/`, `packages/contracts/src/computers/`, `packages/contracts/src/integrations/`, `packages/contracts/src/models/`, `packages/contracts/src/routines/`, `packages/contracts/src/rpc/`, `packages/contracts/src/skills/`, `packages/contracts/src/spaces/`, `packages/contracts/src/threads/`, tangled: one piece (10436 lines)
- wave 2: `packages/logging/src/axiom-sink.ts` (36 lines)
- wave 2: `packages/logging/src/console-sink.ts` (45 lines)
- wave 2: `packages/logging/src/correlation.ts` (51 lines)
- wave 2: `packages/logging/src/logger.ts` (124 lines)
- wave 2: `packages/logging/src/pseudonym.ts` (8 lines)
- wave 3: `apps/www/middleware.ts` (56 lines)
- wave 3: `apps/www/src/agent-index.ts` (87 lines)
- wave 3: `apps/www/src/build-checks.ts` (66 lines)
- wave 3: `infra/devtools/src/builders.mjs` (261 lines)
- wave 3: `infra/devtools/src/github.mjs` (129 lines)
- wave 3: `packages/contracts/src/index.ts` (104 lines)
- wave 3: `packages/core/src/node/` (1883 lines)
- wave 3: `packages/logging/src/best-effort.ts` (15 lines)
- wave 3: `packages/logging/src/console-logger.ts` (7 lines)
- wave 3: `packages/logging/src/env.ts` (41 lines)
- wave 3: `packages/logging/src/event-loop.ts` (27 lines)
- wave 3: `packages/logging/src/expected-failures.ts` (7 lines)
- wave 3: `packages/logging/src/hono.ts` (55 lines)
- wave 3: `packages/logging/src/jobs.ts` (134 lines)
- wave 3: `packages/logging/src/sentry.ts` (184 lines)
- wave 4: `apps/cli/src/client.ts` (98 lines)
- wave 4: `apps/www/src/pricing.ts` (226 lines)
- wave 4: `infra/devtools/server.mjs` (113 lines)
- wave 4: `infra/sandboxes/supervisor/src/computer-spec.ts` (705 lines)
- wave 4: `infra/sandboxes/supervisor/src/request-failures.ts` (8 lines)
- wave 4: `packages/adapter-kit/src/analytics.ts` (10 lines)
- wave 4: `packages/adapter-kit/src/connector-errors.ts` (8 lines)
- wave 4: `packages/adapter-kit/src/model-errors.ts` (155 lines)
- wave 4: `packages/adapter-kit/src/sandbox-errors.ts` (122 lines)
- wave 4: `packages/adapter-kit/src/types.ts` (1303 lines)
- wave 4: `packages/adapter-kit/src/voice-errors.ts` (10 lines)
- wave 4: `packages/adapters/src/runs/` (7 lines)
- wave 4: `packages/auth/src/api-keys.ts` (56 lines)
- wave 4: `packages/auth/src/social-presentation.ts` (41 lines)
- wave 4: `packages/chat-ui/src/table-utils.ts` (202 lines)
- wave 4: `packages/core/src/account/` (590 lines)
- wave 4: `packages/core/src/asks/`, `packages/core/src/avatars/`, `packages/core/src/bots/`, `packages/core/src/calls/`, `packages/core/src/integrations/`, `packages/core/src/messages/`, `packages/core/src/messaging/`, `packages/core/src/models/`, `packages/core/src/primitives/`, `packages/core/src/runs/`, `packages/core/src/threads/`, tangled: one piece (14952 lines)
- wave 4: `packages/core/src/locale/` (144 lines)
- wave 4: `packages/core/src/meetings/` (17 lines)
- wave 4: `packages/core/src/plot/` (924 lines)
- wave 4: `packages/i18n/src/computer-usage.ts` (82 lines)
- wave 4: `packages/i18n/src/model-disconnect.ts` (54 lines)
- wave 4: `packages/i18n/src/model-provider.ts` (15 lines)
- wave 4: `packages/i18n/src/page-review.ts` (21 lines)
- wave 4: `packages/i18n/src/routine-approval.ts` (45 lines)
- wave 4: `packages/i18n/src/search.ts` (16 lines)
- wave 4: `packages/i18n/src/thinking-level.ts` (11 lines)
- wave 4: `packages/logging/src/axiom.ts` (85 lines)
- wave 4: `packages/logging/src/index.ts` (54 lines)
- wave 4: `packages/page-kit/src/validate.ts` (372 lines)
- wave 5: `apps/cli/src/main.ts` (161 lines)
- wave 5: `apps/worker/src/health.ts` (52 lines)
- wave 5: `apps/www/src/analytics.ts` (19 lines)
- wave 5: `apps/www/src/github.ts` (146 lines)
- wave 5: `apps/www/src/structured-data.ts` (209 lines)
- wave 5: `infra/sandboxes/supervisor/src/computer-image.ts` (122 lines)
- wave 5: `infra/sandboxes/supervisor/src/computer-limits.ts` (41 lines)
- wave 5: `infra/sandboxes/supervisor/src/supervisor-logic.ts` (708 lines)
- wave 5: `packages/adapter-kit/src/adapter-context.ts` (15 lines)
- wave 5: `packages/adapter-kit/src/background-jobs.ts` (494 lines)
- wave 5: `packages/adapter-kit/src/decisions.ts` (40 lines)
- wave 5: `packages/adapter-kit/src/media-generation.ts` (32 lines)
- wave 5: `packages/adapter-kit/src/meetings.ts` (44 lines)
- wave 5: `packages/adapter-kit/src/paid-services.ts` (54 lines)
- wave 5: `packages/adapter-kit/src/payments.ts` (130 lines)
- wave 5: `packages/adapter-kit/src/personal-calendar.ts` (17 lines)
- wave 5: `packages/auth/src/social.ts` (212 lines)
- wave 5: `packages/core/src/billing/` (125 lines)
- wave 5: `packages/core/src/computers/` (448 lines)
- wave 5: `packages/core/src/pages/` (73 lines)
- wave 5: `packages/core/src/peers/` (257 lines)
- wave 5: `packages/core/src/routines/` (818 lines)
- wave 5: `packages/core/src/skills/` (725 lines)
- wave 6: `apps/worker/src/health-check.ts` (9 lines)
- wave 6: `apps/www/api/` (25 lines)
- wave 6: `apps/www/src/support-chat.ts` (15 lines)
- wave 6: `infra/sandboxes/supervisor/src/exec.ts` (208 lines)
- wave 6: `infra/sandboxes/supervisor/src/locks.ts` (19 lines)
- wave 6: `packages/adapter-kit/src/interfaces.ts` (574 lines)
- wave 6: `packages/adapter-kit/src/meeting-calendar.ts` (62 lines)
- wave 6: `packages/core/src/agent-import/` (2771 lines)
- wave 6: `packages/core/src/composer/` (1060 lines)
- wave 7: `packages/adapter-kit/src/messaging-installations.ts` (36 lines)
- wave 7: `packages/core/src/index.ts` (166 lines)
- wave 7: `scripts/` (936 lines)
- wave 8: `apps/api/src/client-error-status.ts` (13 lines)
- wave 8: `apps/mobile/lib/cards/` (157 lines)
- wave 8: `apps/mobile/lib/preferences/` (134 lines)
- wave 8: `infra/sandboxes/supervisor/src/context.ts` (72 lines)
- wave 8: `infra/sandboxes/supervisor/src/egress-report.ts` (25 lines)
- wave 8: `infra/updater/src/updater-logic.ts` (194 lines)
- wave 8: `packages/adapter-kit/src/index.ts` (24 lines)
- wave 8: `packages/auth/src/breached-password.ts` (66 lines)
- wave 8: `packages/auth/src/email-copy/` (223 lines)
- wave 8: `packages/i18n/src/activity.ts` (56 lines)
- wave 8: `packages/i18n/src/billing.ts` (54 lines)
- wave 8: `packages/i18n/src/cron.ts` (74 lines)
- wave 8: `packages/i18n/src/identity-display.ts` (14 lines)
- wave 8: `packages/i18n/src/meeting.ts` (87 lines)
- wave 8: `packages/i18n/src/plugin-catalog.ts` (45 lines)
- wave 8: `packages/i18n/src/run-error.ts` (234 lines)
- wave 8: `packages/i18n/src/user-error.ts` (73 lines)
- wave 8: `packages/i18n/src/vault.ts` (179 lines)
- wave 8: `packages/ui-web/src/lib/` (50 lines)
- wave 9: `apps/api/src/messaging/intake/` (97 lines)
- wave 9: `apps/mobile/lib/integrations/` (192 lines)
- wave 9: `apps/web/src/lib/bots/` (122 lines)
- wave 9: `infra/sandboxes/supervisor/src/computer-control.ts` (78 lines)
- wave 9: `infra/sandboxes/supervisor/src/egress.ts` (71 lines)
- wave 9: `infra/sandboxes/supervisor/src/identity.ts` (70 lines)
- wave 9: `infra/sandboxes/supervisor/src/request-limits.ts` (32 lines)
- wave 9: `infra/updater/src/index.ts`, `infra/updater/src/runtime-state.ts`, `infra/updater/src/schedule.ts`, tangled: one piece (1380 lines)
- wave 9: `packages/adapters/src/analytics/` (105 lines)
- wave 9: `packages/adapters/src/providers/billing/stripe/` (1705 lines)
- wave 9: `packages/adapters/src/providers/email/resend/` (139 lines)
- wave 9: `packages/adapters/src/providers/email/smtp/` (190 lines)
- wave 9: `packages/adapters/src/providers/ingress/manual/` (14 lines)
- wave 9: `packages/adapters/src/providers/ingress/tailscale/` (113 lines)
- wave 9: `packages/adapters/src/providers/key/aws-kms/` (124 lines)
- wave 9: `packages/adapters/src/providers/meeting/emulator/` (47 lines)
- wave 9: `packages/adapters/src/providers/meeting/recall/` (1235 lines)
- wave 9: `packages/adapters/src/providers/partner-program/dub/` (65 lines)
- wave 9: `packages/adapters/src/providers/payment-wallet/link/` (545 lines)
- wave 9: `packages/auth/scripts/` (29 lines)
- wave 9: `packages/db/src/account/`, `packages/db/src/billing/`, `packages/db/src/bots/`, `packages/db/src/computers/`, `packages/db/src/database/`, `packages/db/src/encryption/`, `packages/db/src/history/`, `packages/db/src/pages/`, `packages/db/src/runs/`, `packages/db/src/spaces/`, `packages/db/src/threads/`, tangled: one piece (18000 lines)
- wave 9: `packages/testkit/src/apps/` (2075 lines)
- wave 9: `packages/testkit/src/model-emulator.ts` (204 lines)
- wave 10: `apps/mobile/index.ts` (7 lines)
- wave 10: `infra/sandboxes/supervisor/src/networks.ts` (269 lines)
- wave 10: `packages/adapters/src/ingress/` (47 lines)
- wave 10: `packages/db/src/messaging/` (317 lines)
- wave 10: `packages/db/src/models/` (675 lines)
- wave 10: `packages/db/src/speech/` (160 lines)
- wave 11: `infra/sandboxes/supervisor/src/readiness.ts` (59 lines)
- wave 11: `infra/sandboxes/supervisor/src/screens.ts` (215 lines)
- wave 11: `packages/db/src/index.ts` (103 lines)
- wave 12: `infra/sandboxes/supervisor/src/routes.ts` (1143 lines)
- wave 12: `packages/adapters/src/locks/` (30 lines)
- wave 12: `packages/adapters/src/meetings/` (1120 lines)
- wave 12: `packages/adapters/src/webhooks/` (257 lines)
- wave 12: `packages/auth/src/directory.ts` (116 lines)
- wave 12: `packages/auth/src/token-storage.ts` (70 lines)
- wave 12: `packages/memory/src/index.ts` (163 lines)
- wave 12: `packages/testkit/src/pin-test-env.ts` (93 lines)
- wave 12: `packages/testkit/src/system-db.ts` (1 line)
- wave 13: `infra/sandboxes/supervisor/src/index.ts` (51 lines)
- wave 13: `packages/adapters/src/meetings/calendar/` (1258 lines)
- wave 13: `packages/auth/src/oidc.ts` (275 lines)
- wave 13: `packages/testkit/src/discard-bot-intro.ts` (84 lines)
- wave 13: `packages/ui-web/src/index.ts` (61 lines)
- wave 14: `packages/adapters/src/approvals/`, `packages/adapters/src/billing/`, `packages/adapters/src/bots/`, `packages/adapters/src/browser/`, `packages/adapters/src/calls/`, `packages/adapters/src/cli-models/`, `packages/adapters/src/cloud-agents/`, `packages/adapters/src/computers/`, `packages/adapters/src/computers/host/`, `packages/adapters/src/computers/sandbox/`, `packages/adapters/src/computers/screens/`, `packages/adapters/src/integrations/`, `packages/adapters/src/mcp/`, `packages/adapters/src/media/`, `packages/adapters/src/memory/`, `packages/adapters/src/messaging/`, `packages/adapters/src/messaging/intake/`, `packages/adapters/src/messaging/team-chat/`, `packages/adapters/src/model-credits/`, `packages/adapters/src/models/`, `packages/adapters/src/models/credits/`, `packages/adapters/src/models/endpoints/`, `packages/adapters/src/network/`, `packages/adapters/src/notifications/`, `packages/adapters/src/pages/`, `packages/adapters/src/payments/`, `packages/adapters/src/personal-calendar/`, `packages/adapters/src/providers/agent-cli/antigravity/`, `packages/adapters/src/providers/agent-cli/opencode/`, `packages/adapters/src/providers/browser/lightpanda/`, `packages/adapters/src/providers/cli-model/claude-code/`, `packages/adapters/src/providers/cloud-agent/cursor/`, `packages/adapters/src/providers/cloud-agent/t3code/`, `packages/adapters/src/providers/component-discovery/21st/`, `packages/adapters/src/providers/computer/boat/`, `packages/adapters/src/providers/computer/boxd/`, `packages/adapters/src/providers/computer/createos/`, `packages/adapters/src/providers/computer/daytona/`, `packages/adapters/src/providers/computer/desktop/`, `packages/adapters/src/providers/computer/docker/`, `packages/adapters/src/providers/computer/e2b/`, `packages/adapters/src/providers/computer/fake/`, `packages/adapters/src/providers/computer/incus/`, `packages/adapters/src/providers/computer/instabox/`, `packages/adapters/src/providers/computer/kubernetes/`, `packages/adapters/src/providers/computer/local-vm/`, `packages/adapters/src/providers/computer/none/`, `packages/adapters/src/providers/computer/novita/`, `packages/adapters/src/providers/computer/railway/`, `packages/adapters/src/providers/computer/wuying/`, `packages/adapters/src/providers/decision/openrouter/`, `packages/adapters/src/providers/decision/typesafe/`, `packages/adapters/src/providers/integration/composio/`, `packages/adapters/src/providers/integration/pipedream/`, `packages/adapters/src/providers/media/freellmapi/`, `packages/adapters/src/providers/media/openai/`, `packages/adapters/src/providers/media/openrouter/`, `packages/adapters/src/providers/media/pollinations/`, `packages/adapters/src/providers/memory/hindsight/`, `packages/adapters/src/providers/memory/honcho/`, `packages/adapters/src/providers/memory/mnemoverse/`, `packages/adapters/src/providers/memory/serenity/`, `packages/adapters/src/providers/memory/supermemory/`, `packages/adapters/src/providers/messaging/lark/`, `packages/adapters/src/providers/messaging/photon/`, `packages/adapters/src/providers/messaging/sendblue/`, `packages/adapters/src/providers/messaging/slack/`, `packages/adapters/src/providers/messaging/teams/`, `packages/adapters/src/providers/messaging/telegram/`, `packages/adapters/src/providers/messaging/whatsapp/`, `packages/adapters/src/providers/object-storage/azure-blob/`, `packages/adapters/src/providers/object-storage/s3/`, `packages/adapters/src/providers/paid-service/treg/`, `packages/adapters/src/providers/secret-store/infisical/`, `packages/adapters/src/providers/site-check/lighthouse/`, `packages/adapters/src/providers/site-check/pa11y/`, `packages/adapters/src/providers/site-check/playwright/`, `packages/adapters/src/providers/voice/cartesia/`, `packages/adapters/src/providers/voice/elevenlabs/`, `packages/adapters/src/providers/voice/fish-audio/`, `packages/adapters/src/providers/voice/macos/`, `packages/adapters/src/providers/voice/openai-compatible/`, `packages/adapters/src/providers/voice/openai/`, `packages/adapters/src/providers/voice/openrouter/`, `packages/adapters/src/providers/voice/scripted/`, `packages/adapters/src/providers/voice/xai/`, `packages/adapters/src/providers/web/fake/`, `packages/adapters/src/providers/web/keenable/`, `packages/adapters/src/providers/web/keyless-http/`, `packages/adapters/src/providers/web/parallel/`, `packages/adapters/src/routines/`, `packages/adapters/src/runs/assembly/`, `packages/adapters/src/runs/executor/`, `packages/adapters/src/runs/lifecycle/`, `packages/adapters/src/runs/tools/`, `packages/adapters/src/runs/turn/`, `packages/adapters/src/runs/wakeups/`, `packages/adapters/src/runtime/`, `packages/adapters/src/runtime/acp/`, `packages/adapters/src/runtime/context/`, `packages/adapters/src/runtime/pi/`, `packages/adapters/src/runtime/pi/models/`, `packages/adapters/src/runtime/pi/stream/`, `packages/adapters/src/runtime/pi/tools/`, `packages/adapters/src/runtime/pi/usage/`, `packages/adapters/src/secrets/`, `packages/adapters/src/secrets/vault/`, `packages/adapters/src/server/`, `packages/adapters/src/storage/`, `packages/adapters/src/tasks/`, `packages/adapters/src/tools/`, `packages/adapters/src/voice/`, `packages/adapters/src/web-projects/`, `packages/adapters/src/web/`, tangled: one piece (147527 lines)
- wave 14: `packages/auth/src/account-security.ts` (134 lines)
- wave 15: `apps/desktop/src/main/`, `apps/desktop/src/main/auth/`, `apps/desktop/src/main/ipc/`, `apps/desktop/src/main/setup/`, `apps/desktop/src/main/system/`, `apps/desktop/src/main/this-computer/`, `apps/desktop/src/main/updates/`, `apps/desktop/src/main/windows/`, tangled: one piece (8697 lines)
- wave 15: `apps/web/server/` (1785 lines)
- wave 15: `apps/web/src/lib/billing/` (30 lines)
- wave 15: `apps/web/src/lib/chat/` (220 lines)
- wave 15: `apps/web/src/lib/computers/` (247 lines)
- wave 15: `apps/web/src/monitoring-bootstrap.ts` (5 lines)
- wave 15: `packages/adapters/src/email/` (433 lines)
- wave 15: `packages/auth/src/identity-confirmation.ts` (156 lines)
- wave 16: `apps/desktop/scripts/` (176 lines)
- wave 16: `packages/adapters/src/index.ts` (347 lines)
- wave 16: `packages/auth/src/index.ts` (1016 lines)
- wave 17: `apps/api/src/spaces/` (593 lines)
- wave 17: `apps/worker/src/index.ts` (348 lines)
- wave 17: `packages/testkit/src/computers/` (653 lines)
- wave 17: `packages/testkit/src/index.ts` (6 lines)
- wave 17: `packages/testkit/src/page-browser-bench/` (469 lines)
- wave 17: `packages/testkit/src/plugin-marketplace-fixture.ts` (177 lines)
- wave 18: `apps/api/src/account/`, `apps/api/src/auth/`, `apps/api/src/billing/`, `apps/api/src/bot-access/`, `apps/api/src/bots/`, `apps/api/src/calls/`, `apps/api/src/computers/`, `apps/api/src/content/`, `apps/api/src/email/`, `apps/api/src/env.ts`, `apps/api/src/http/`, `apps/api/src/integrations/`, `apps/api/src/meetings/`, `apps/api/src/meetings/calendar/`, `apps/api/src/messaging/`, `apps/api/src/models/`, `apps/api/src/router.ts`, `apps/api/src/routes/`, `apps/api/src/routines/`, `apps/api/src/rpc-errors.ts`, `apps/api/src/telemetry/`, `apps/api/src/threads/`, `apps/api/src/voice/`, `apps/api/src/webhooks/`, tangled: one piece (37323 lines)
- wave 18: `packages/testkit/src/evals/`, `packages/testkit/src/evals/suites/`, tangled: one piece (12603 lines)
- wave 19: `apps/api/src/cli/admin/` (867 lines)
- wave 19: `apps/api/src/meetings/media/` (834 lines)
- wave 19: `apps/api/src/router-test-support.ts` (32 lines)
- wave 19: `packages/testkit/src/flows/` (1543 lines)
- wave 20: `apps/api/src/app.ts` (941 lines)
- wave 20: `apps/api/src/cli/` (1173 lines)
- wave 21: `apps/api/src/index.ts` (61 lines)
- wave 21: `packages/testkit/src/cli/` (3164 lines)
- wave 22: `packages/testkit/src/screenshots/` (3644 lines)
- wave 23: `packages/testkit/src/performance/` (2419 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through apps/desktop/src/main/auth/browser-auth.ts, apps/desktop/src/main/this-computer/local-stack.ts, apps/mobile/lib/calls/call-deps.ts, apps/mobile/lib/composer/composer-dictation.ts, apps/web/server/standalone-server.ts, apps/web/src/lib/calls/call-session.ts, apps/web/src/lib/platform/client-update.ts, apps/web/src/pages/shell/composer/hold-to-talk.tsx, infra/ai-gateway/server.mjs, infra/devtools/server.mjs, infra/devtools/src/proc.mjs, packages/adapters/src/computers/host/host-computer-server.ts, packages/adapters/src/mcp/mcp-emulator.ts, packages/adapters/src/providers/computer/docker/docker-sandbox.test-support.ts, packages/adapters/src/providers/computer/fake/fake-screen.ts, packages/adapters/src/providers/computer/fake/fake-terminal.ts, packages/adapters/src/runtime/acp/acp-tool-server.ts, packages/core/src/node/terminal-server.ts, packages/testkit/src/apps/mcp-host.ts, packages/testkit/src/cli/topology.ts, packages/testkit/src/computers/computer-replay-fixture.ts, packages/testkit/src/flows/connect-mcp.ts, packages/testkit/src/model-emulator.ts, packages/testkit/src/performance/delay-proxy.ts, packages/testkit/src/screenshots/ios-app-screenshots.ts, packages/testkit/src/screenshots/mobile-screenshots.ts, scripts/agent-import-defaults.mjs, scripts/build-server-bundle.mjs, scripts/build-server.mjs, scripts/dev-watch.mjs, scripts/dev.mjs, scripts/exploratory-qa/explore.mjs, scripts/exploratory-qa/file-issues.mjs, scripts/wuying-web-sdk.mjs. Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (error text): `app replay` compares the original's error messages (error bodies) byte for byte. Is their exact wording part of the contract (scripts or users match on it)?

> Keep it exact (the default) when anything reads the messages; otherwise record with `--error-bodies status-only`, so a case that fails with the original's exit code or status passes on other wording

**D3** (keep apps/mobile/app/): apps/mobile/app/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D4** (keep apps/mobile/app/(settings)/): apps/mobile/app/(settings)/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D5** (keep apps/mobile/components/bots/): apps/mobile/components/bots/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D6** (keep apps/mobile/components/calls/): apps/mobile/components/calls/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D7** (keep apps/mobile/components/cards/): apps/mobile/components/cards/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D8** (keep apps/mobile/components/composer/): apps/mobile/components/composer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D9** (keep apps/mobile/components/computers/): apps/mobile/components/computers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D10** (keep apps/mobile/components/inbox/): apps/mobile/components/inbox/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D11** (keep apps/mobile/components/integrations/): apps/mobile/components/integrations/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D12** (keep apps/mobile/components/media/): apps/mobile/components/media/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D13** (keep apps/mobile/components/messages/): apps/mobile/components/messages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D14** (keep apps/mobile/components/models/): apps/mobile/components/models/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D15** (keep apps/mobile/components/routines/): apps/mobile/components/routines/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D16** (keep apps/mobile/components/thread/): apps/mobile/components/thread/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D17** (keep apps/mobile/components/thread/header/): apps/mobile/components/thread/header/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D18** (keep apps/mobile/components/vault/): apps/mobile/components/vault/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D19** (keep apps/mobile/lib/board/): apps/mobile/lib/board/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D20** (keep apps/mobile/lib/fonts/): apps/mobile/lib/fonts/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D21** (keep apps/mobile/lib/thread/scroll/): apps/mobile/lib/thread/scroll/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D22** (keep apps/mobile/lib/vault/): apps/mobile/lib/vault/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D23** (keep apps/web/src/App.tsx): apps/web/src/App.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D24** (keep apps/web/src/components/): apps/web/src/components/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D25** (keep apps/web/src/components/ai/): apps/web/src/components/ai/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D26** (keep apps/web/src/components/models/): apps/web/src/components/models/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D27** (keep apps/web/src/components/teach/): apps/web/src/components/teach/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D28** (keep apps/web/src/lib/): apps/web/src/lib/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D29** (keep apps/web/src/lib/auth/): apps/web/src/lib/auth/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D30** (keep apps/web/src/lib/integrations/): apps/web/src/lib/integrations/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D31** (keep apps/web/src/lib/pages/): apps/web/src/lib/pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D32** (keep apps/web/src/lib/routines/): apps/web/src/lib/routines/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D33** (keep apps/web/src/lib/spaces/): apps/web/src/lib/spaces/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D34** (keep apps/web/src/main.tsx): apps/web/src/main.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D35** (keep apps/web/src/pages/): apps/web/src/pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D36** (keep apps/web/src/pages/download/): apps/web/src/pages/download/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D37** (keep apps/web/src/pages/onboarding/): apps/web/src/pages/onboarding/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D38** (keep apps/web/src/pages/shell/computers/): apps/web/src/pages/shell/computers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D39** (keep apps/www/src/components/): apps/www/src/components/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D40** (keep apps/www/src/layouts/): apps/www/src/layouts/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D41** (keep apps/www/src/pages/): apps/www/src/pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D42** (keep apps/www/src/pages/docs/): apps/www/src/pages/docs/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D43** (keep infra/devtools/templates/website-next/app/): infra/devtools/templates/website-next/app/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D44** (keep infra/devtools/templates/website/src/): infra/devtools/templates/website/src/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D45** (keep packages/auth/src/agent-import-email.tsx): packages/auth/src/agent-import-email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D46** (keep packages/auth/src/email.tsx): packages/auth/src/email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D47** (keep packages/auth/src/home-deletion-email.tsx): packages/auth/src/home-deletion-email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D48** (keep packages/auth/src/model-connection-email.tsx): packages/auth/src/model-connection-email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D49** (keep packages/auth/src/organization-invitation-email.tsx): packages/auth/src/organization-invitation-email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D50** (keep packages/auth/src/plugin-submission-email.tsx): packages/auth/src/plugin-submission-email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D51** (keep packages/auth/src/referral-email.tsx): packages/auth/src/referral-email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D52** (keep packages/auth/src/welcome-email.tsx): packages/auth/src/welcome-email.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D53** (keep packages/chat-ui/src/enriched-markdown-test-stub.tsx): packages/chat-ui/src/enriched-markdown-test-stub.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D54** (keep packages/chat-ui/src/hooks.ts): packages/chat-ui/src/hooks.ts stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D55** (keep packages/chat-ui/src/icons.tsx): packages/chat-ui/src/icons.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D56** (keep packages/chat-ui/src/markdown-copy.tsx): packages/chat-ui/src/markdown-copy.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D57** (keep packages/chat-ui/src/markdown-link-prompt.tsx): packages/chat-ui/src/markdown-link-prompt.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D58** (keep packages/chat-ui/src/markdown-table.tsx): packages/chat-ui/src/markdown-table.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D59** (keep packages/chat-ui/src/markdown.native.tsx): packages/chat-ui/src/markdown.native.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D60** (keep packages/chat-ui/src/markdown.ts): packages/chat-ui/src/markdown.ts stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D61** (keep packages/chat-ui/src/markdown.web.tsx): packages/chat-ui/src/markdown.web.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D62** (keep packages/chat-ui/src/mermaid.web.ts): packages/chat-ui/src/mermaid.web.ts stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D63** (keep packages/chat-ui/src/native-test-stubs.tsx): packages/chat-ui/src/native-test-stubs.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D64** (keep packages/chat-ui/src/native/): packages/chat-ui/src/native/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D65** (keep packages/chat-ui/src/page-state.ts): packages/chat-ui/src/page-state.ts stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D66** (keep packages/chat-ui/src/use-compatible-model-discovery.ts): packages/chat-ui/src/use-compatible-model-discovery.ts stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D67** (keep packages/page-kit/src/kit/): packages/page-kit/src/kit/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D68** (keep packages/page-kit/src/runtime.tsx): packages/page-kit/src/runtime.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D69** (keep packages/ui-web/src/app-mark-stack.tsx): packages/ui-web/src/app-mark-stack.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D70** (keep packages/ui-web/src/bot-avatar-activity.tsx): packages/ui-web/src/bot-avatar-activity.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D71** (keep packages/ui-web/src/bot-avatar.tsx): packages/ui-web/src/bot-avatar.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D72** (keep packages/ui-web/src/components/ui/): packages/ui-web/src/components/ui/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D73** (keep packages/ui-web/src/copy-text-fallback.tsx): packages/ui-web/src/copy-text-fallback.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D74** (keep packages/ui-web/src/copy-text.ts): packages/ui-web/src/copy-text.ts stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D75** (keep packages/ui-web/src/group-avatar.tsx): packages/ui-web/src/group-avatar.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D76** (keep packages/ui-web/src/hooks/): packages/ui-web/src/hooks/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D77** (keep packages/ui-web/src/logo-avatar-body.tsx): packages/ui-web/src/logo-avatar-body.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D78** (keep packages/ui-web/src/logo-avatar.tsx): packages/ui-web/src/logo-avatar.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D79** (keep packages/ui-web/src/model-settings-fields.tsx): packages/ui-web/src/model-settings-fields.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D80** (keep packages/ui-web/src/section-heading.tsx): packages/ui-web/src/section-heading.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D81** (blocked apps/mobile/metro-transformer.js): apps/mobile/metro-transformer.js is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D82** (blocked scripts/checks/): scripts/checks/ is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D83** (blocked scripts/exploratory-qa/): scripts/exploratory-qa/ is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D84** (dependency tsx): No crate does what tsx does (declared, no unit imports it; Loads TS/JS config or plugins at runtime. Keep loading in JS and pass data to Rust). Reimplement what the app uses, or drop the feature?

> Reimplement only the part the app uses, proved by its recorded cases

**D85** (dependency vite): No crate does what vite does (declared, no unit imports it; Dev server or UI framework: keep in JS). Reimplement what the app uses, or drop the feature?

> Reimplement only the part the app uses, proved by its recorded cases

**D86** (dependency @lingui/core): Which crate replaces @lingui/core (used by 48 units)?

> Research it against primary sources into rust/research/@lingui-core.md before porting what uses it

**D87** (dependency @lingui/react): Which crate replaces @lingui/react (used by 27 units)?

> Research it against primary sources into rust/research/@lingui-react.md before porting what uses it

**D88** (dependency react-native): Which crate replaces react-native (used by 20 units)?

> Research it against primary sources into rust/research/react-native.md before porting what uses it

**D89** (dependency @tanstack/react-query): Which crate replaces @tanstack/react-query (used by 15 units)?

> Research it against primary sources into rust/research/@tanstack-react-query.md before porting what uses it

**D90** (dependency expo-router): Which crate replaces expo-router (used by 14 units)?

> Research it against primary sources into rust/research/expo-router.md before porting what uses it

**D91** (dependency @expo/ui): Which crate replaces @expo/ui (used by 13 units)?

> Research it against primary sources into rust/research/@expo-ui.md before porting what uses it

**D92** (dependency better-auth): Which crate replaces better-auth (used by 9 units)?

> Research it against primary sources into rust/research/better-auth.md before porting what uses it

**D93** (dependency react-native-reanimated): Which crate replaces react-native-reanimated (used by 9 units)?

> Research it against primary sources into rust/research/react-native-reanimated.md before porting what uses it

**D94** (dependency react-native-safe-area-context): Which crate replaces react-native-safe-area-context (used by 9 units)?

> Research it against primary sources into rust/research/react-native-safe-area-context.md before porting what uses it

**D95** (dependency @hono/node-server): Which crate replaces @hono/node-server (used by 8 units)?

> Research it against primary sources into rust/research/@hono-node-server.md before porting what uses it

**D96** (dependency expo-clipboard): Which crate replaces expo-clipboard (used by 8 units)?

> Research it against primary sources into rust/research/expo-clipboard.md before porting what uses it

**D97** (dependency lucide-react): Which crate replaces lucide-react (used by 8 units)?

> Research it against primary sources into rust/research/lucide-react.md before porting what uses it

**D98** (dependency react-email): Which crate replaces react-email (used by 8 units)?

> Research it against primary sources into rust/research/react-email.md before porting what uses it

**D99** (dependency @orpc/server): Which crate replaces @orpc/server (used by 7 units)?

> Research it against primary sources into rust/research/@orpc-server.md before porting what uses it

**D100** (dependency react-native-svg): Which crate replaces react-native-svg (used by 7 units)?

> Research it against primary sources into rust/research/react-native-svg.md before porting what uses it

**D101** (dependency react-router-dom): Which crate replaces react-router-dom (used by 7 units)?

> Research it against primary sources into rust/research/react-router-dom.md before porting what uses it

**D102** (dependency react-native-keyboard-controller): Which crate replaces react-native-keyboard-controller (used by 5 units)?

> Research it against primary sources into rust/research/react-native-keyboard-controller.md before porting what uses it

**D103** (dependency vitest): Which crate replaces vitest (used by 5 units)?

> Research it against primary sources into rust/research/vitest.md before porting what uses it

**D104** (dependency expo-secure-store): Which crate replaces expo-secure-store (used by 4 units)?

> Research it against primary sources into rust/research/expo-secure-store.md before porting what uses it

**D105** (dependency react-dom): Which crate replaces react-dom (used by 4 units)?

> Research it against primary sources into rust/research/react-dom.md before porting what uses it

**D106** (dependency @modelcontextprotocol/sdk): Which crate replaces @modelcontextprotocol/sdk (used by 3 units)?

> Research it against primary sources into rust/research/@modelcontextprotocol-sdk.md before porting what uses it

**D107** (dependency @orpc/contract): Which crate replaces @orpc/contract (used by 3 units)?

> Research it against primary sources into rust/research/@orpc-contract.md before porting what uses it

**D108** (dependency esbuild): Which crate replaces esbuild (used by 3 units)?

> Research it against primary sources into rust/research/esbuild.md before porting what uses it

**D109** (dependency expo): Which crate replaces expo (used by 3 units)?

> Research it against primary sources into rust/research/expo.md before porting what uses it

**D110** (dependency expo-web-browser): Which crate replaces expo-web-browser (used by 3 units)?

> Research it against primary sources into rust/research/expo-web-browser.md before porting what uses it

**D111** (dependency fflate): Which crate replaces fflate (used by 3 units)?

> Research it against primary sources into rust/research/fflate.md before porting what uses it

**D112** (dependency react-native-gesture-handler): Which crate replaces react-native-gesture-handler (used by 3 units)?

> Research it against primary sources into rust/research/react-native-gesture-handler.md before porting what uses it

**D113** (dependency react-native-webview): Which crate replaces react-native-webview (used by 3 units)?

> Research it against primary sources into rust/research/react-native-webview.md before porting what uses it

**D114** (dependency react-native-worklets): Which crate replaces react-native-worklets (used by 3 units)?

> Research it against primary sources into rust/research/react-native-worklets.md before porting what uses it

**D115** (dependency remark-gfm): Which crate replaces remark-gfm (used by 3 units)?

> Research it against primary sources into rust/research/remark-gfm.md before porting what uses it

**D116** (dependency remark-parse): Which crate replaces remark-parse (used by 3 units)?

> Research it against primary sources into rust/research/remark-parse.md before porting what uses it

**D117** (dependency sucrase): Which crate replaces sucrase (used by 3 units)?

> Research it against primary sources into rust/research/sucrase.md before porting what uses it

**D118** (dependency unified): Which crate replaces unified (used by 3 units)?

> Research it against primary sources into rust/research/unified.md before porting what uses it

**D119** (dependency @aws-sdk/client-s3): Which crate replaces @aws-sdk/client-s3 (used by 2 units)?

> Research it against primary sources into rust/research/@aws-sdk-client-s3.md before porting what uses it

**D120** (dependency @better-auth/passkey): Which crate replaces @better-auth/passkey (used by 2 units)?

> Research it against primary sources into rust/research/@better-auth-passkey.md before porting what uses it

**D121** (dependency @orpc/client): Which crate replaces @orpc/client (used by 2 units)?

> Research it against primary sources into rust/research/@orpc-client.md before porting what uses it

**D122** (dependency @react-native-vector-icons/ionicons): Which crate replaces @react-native-vector-icons/ionicons (used by 2 units)?

> Research it against primary sources into rust/research/@react-native-vector-icons-ionicons.md before porting what uses it

**D123** (dependency @react-three/drei): Which crate replaces @react-three/drei (used by 2 units)?

> Research it against primary sources into rust/research/@react-three-drei.md before porting what uses it

**D124** (dependency @react-three/fiber): Which crate replaces @react-three/fiber (used by 2 units)?

> Research it against primary sources into rust/research/@react-three-fiber.md before porting what uses it

**D125** (dependency @ronradtke/react-native-markdown-display): Which crate replaces @ronradtke/react-native-markdown-display (used by 2 units)?

> Research it against primary sources into rust/research/@ronradtke-react-native-markdown-display.md before porting what uses it

**D126** (dependency class-variance-authority): Which crate replaces class-variance-authority (used by 2 units)?

> Research it against primary sources into rust/research/class-variance-authority.md before porting what uses it

**D127** (dependency croner): Which crate replaces croner (used by 2 units)?

> Research it against primary sources into rust/research/croner.md before porting what uses it

**D128** (dependency electron): Which crate replaces electron (used by 2 units)?

> Research it against primary sources into rust/research/electron.md before porting what uses it

**D129** (dependency expo-application): Which crate replaces expo-application (used by 2 units)?

> Research it against primary sources into rust/research/expo-application.md before porting what uses it

**D130** (dependency expo-audio): Which crate replaces expo-audio (used by 2 units)?

> Research it against primary sources into rust/research/expo-audio.md before porting what uses it

**D131** (dependency expo-document-picker): Which crate replaces expo-document-picker (used by 2 units)?

> Research it against primary sources into rust/research/expo-document-picker.md before porting what uses it

**D132** (dependency expo-file-system): Which crate replaces expo-file-system (used by 2 units)?

> Research it against primary sources into rust/research/expo-file-system.md before porting what uses it

**D133** (dependency expo-notifications): Which crate replaces expo-notifications (used by 2 units)?

> Research it against primary sources into rust/research/expo-notifications.md before porting what uses it

**D134** (dependency expo-speech): Which crate replaces expo-speech (used by 2 units)?

> Research it against primary sources into rust/research/expo-speech.md before porting what uses it

**D135** (dependency expo-splash-screen): Which crate replaces expo-splash-screen (used by 2 units)?

> Research it against primary sources into rust/research/expo-splash-screen.md before porting what uses it

**D136** (dependency expo-updates): Which crate replaces expo-updates (used by 2 units)?

> Research it against primary sources into rust/research/expo-updates.md before porting what uses it

**D137** (dependency mermaid): Which crate replaces mermaid (used by 2 units)?

> Research it against primary sources into rust/research/mermaid.md before porting what uses it

**D138** (dependency tldts): Which crate replaces tldts (used by 2 units)?

> Research it against primary sources into rust/research/tldts.md before porting what uses it

**D139** (dependency @alicloud/appstream-center20210218): Which crate replaces @alicloud/appstream-center20210218 (used by 1 unit)?

> Research it against primary sources into rust/research/@alicloud-appstream-center20210218.md before porting what uses it

**D140** (dependency @alicloud/ecd20200930): Which crate replaces @alicloud/ecd20200930 (used by 1 unit)?

> Research it against primary sources into rust/research/@alicloud-ecd20200930.md before porting what uses it

**D141** (dependency @alicloud/openapi-core): Which crate replaces @alicloud/openapi-core (used by 1 unit)?

> Research it against primary sources into rust/research/@alicloud-openapi-core.md before porting what uses it

**D142** (dependency @aws-sdk/client-kms): Which crate replaces @aws-sdk/client-kms (used by 1 unit)?

> Research it against primary sources into rust/research/@aws-sdk-client-kms.md before porting what uses it

**D143** (dependency @axiomhq/js): Which crate replaces @axiomhq/js (used by 1 unit)?

> Research it against primary sources into rust/research/@axiomhq-js.md before porting what uses it

**D144** (dependency @azure/identity): Which crate replaces @azure/identity (used by 1 unit)?

> Research it against primary sources into rust/research/@azure-identity.md before porting what uses it

**D145** (dependency @azure/storage-blob): Which crate replaces @azure/storage-blob (used by 1 unit)?

> Research it against primary sources into rust/research/@azure-storage-blob.md before porting what uses it

**D146** (dependency @base-ui/react): Which crate replaces @base-ui/react (used by 1 unit)?

> Research it against primary sources into rust/research/@base-ui-react.md before porting what uses it

**D147** (dependency @better-auth/api-key): Which crate replaces @better-auth/api-key (used by 1 unit)?

> Research it against primary sources into rust/research/@better-auth-api-key.md before porting what uses it

**D148** (dependency @better-auth/expo): Which crate replaces @better-auth/expo (used by 1 unit)?

> Research it against primary sources into rust/research/@better-auth-expo.md before porting what uses it

**D149** (dependency @better-auth/scim): Which crate replaces @better-auth/scim (used by 1 unit)?

> Research it against primary sources into rust/research/@better-auth-scim.md before porting what uses it

**D150** (dependency @boatdev/sdk): Which crate replaces @boatdev/sdk (used by 1 unit)?

> Research it against primary sources into rust/research/@boatdev-sdk.md before porting what uses it

**D151** (dependency @boxd-sh/sdk): Which crate replaces @boxd-sh/sdk (used by 1 unit)?

> Research it against primary sources into rust/research/@boxd-sh-sdk.md before porting what uses it

**D152** (dependency @chat-adapter/shared): Which crate replaces @chat-adapter/shared (used by 1 unit)?

> Research it against primary sources into rust/research/@chat-adapter-shared.md before porting what uses it

**D153** (dependency @chat-adapter/slack): Which crate replaces @chat-adapter/slack (used by 1 unit)?

> Research it against primary sources into rust/research/@chat-adapter-slack.md before porting what uses it

**D154** (dependency @chat-adapter/state-memory): Which crate replaces @chat-adapter/state-memory (used by 1 unit)?

> Research it against primary sources into rust/research/@chat-adapter-state-memory.md before porting what uses it

**D155** (dependency @chat-adapter/teams): Which crate replaces @chat-adapter/teams (used by 1 unit)?

> Research it against primary sources into rust/research/@chat-adapter-teams.md before porting what uses it

**D156** (dependency @chat-adapter/telegram): Which crate replaces @chat-adapter/telegram (used by 1 unit)?

> Research it against primary sources into rust/research/@chat-adapter-telegram.md before porting what uses it

**D157** (dependency @chat-adapter/whatsapp): Which crate replaces @chat-adapter/whatsapp (used by 1 unit)?

> Research it against primary sources into rust/research/@chat-adapter-whatsapp.md before porting what uses it

**D158** (dependency @composio/core): Which crate replaces @composio/core (used by 1 unit)?

> Research it against primary sources into rust/research/@composio-core.md before porting what uses it

**D159** (dependency @darabonba/typescript): Which crate replaces @darabonba/typescript (used by 1 unit)?

> Research it against primary sources into rust/research/@darabonba-typescript.md before porting what uses it

**D160** (dependency @daytona/sdk): Which crate replaces @daytona/sdk (used by 1 unit)?

> Research it against primary sources into rust/research/@daytona-sdk.md before porting what uses it

**D161** (dependency @e2b/desktop): Which crate replaces @e2b/desktop (used by 1 unit)?

> Research it against primary sources into rust/research/@e2b-desktop.md before porting what uses it

**D162** (dependency @earendil-works/pi-agent-core): Which crate replaces @earendil-works/pi-agent-core (used by 1 unit)?

> Research it against primary sources into rust/research/@earendil-works-pi-agent-core.md before porting what uses it

**D163** (dependency @earendil-works/pi-ai): Which crate replaces @earendil-works/pi-ai (used by 1 unit)?

> Research it against primary sources into rust/research/@earendil-works-pi-ai.md before porting what uses it

**D164** (dependency @insforge/instabox-sdk): Which crate replaces @insforge/instabox-sdk (used by 1 unit)?

> Research it against primary sources into rust/research/@insforge-instabox-sdk.md before porting what uses it

**D165** (dependency @kubernetes/client-node): Which crate replaces @kubernetes/client-node (used by 1 unit)?

> Research it against primary sources into rust/research/@kubernetes-client-node.md before porting what uses it

**D166** (dependency @larksuiteoapi/node-sdk): Which crate replaces @larksuiteoapi/node-sdk (used by 1 unit)?

> Research it against primary sources into rust/research/@larksuiteoapi-node-sdk.md before porting what uses it

**D167** (dependency @lingui/message-utils): Which crate replaces @lingui/message-utils (used by 1 unit)?

> Research it against primary sources into rust/research/@lingui-message-utils.md before porting what uses it

**D168** (dependency @lingui/metro-transformer): Which crate replaces @lingui/metro-transformer (used by 1 unit)?

> Research it against primary sources into rust/research/@lingui-metro-transformer.md before porting what uses it

**D169** (dependency @mozilla/readability): Which crate replaces @mozilla/readability (used by 1 unit)?

> Research it against primary sources into rust/research/@mozilla-readability.md before porting what uses it

**D170** (dependency @observablehq/plot): Which crate replaces @observablehq/plot (used by 1 unit)?

> Research it against primary sources into rust/research/@observablehq-plot.md before porting what uses it

**D171** (dependency @opentelemetry/api): Which crate replaces @opentelemetry/api (used by 1 unit)?

> Research it against primary sources into rust/research/@opentelemetry-api.md before porting what uses it

**D172** (dependency @opentelemetry/exporter-trace-otlp-http): Which crate replaces @opentelemetry/exporter-trace-otlp-http (used by 1 unit)?

> Research it against primary sources into rust/research/@opentelemetry-exporter-trace-otlp-http.md before porting what uses it

**D173** (dependency @opentelemetry/resources): Which crate replaces @opentelemetry/resources (used by 1 unit)?

> Research it against primary sources into rust/research/@opentelemetry-resources.md before porting what uses it

**D174** (dependency @opentelemetry/sdk-trace): Which crate replaces @opentelemetry/sdk-trace (used by 1 unit)?

> Research it against primary sources into rust/research/@opentelemetry-sdk-trace.md before porting what uses it

**D175** (dependency @orpc/tanstack-query): Which crate replaces @orpc/tanstack-query (used by 1 unit)?

> Research it against primary sources into rust/research/@orpc-tanstack-query.md before porting what uses it

**D176** (dependency @photon-ai/chat-adapter-imessage): Which crate replaces @photon-ai/chat-adapter-imessage (used by 1 unit)?

> Research it against primary sources into rust/research/@photon-ai-chat-adapter-imessage.md before porting what uses it

**D177** (dependency @playwright/test): Which crate replaces @playwright/test (used by 1 unit)?

> Research it against primary sources into rust/research/@playwright-test.md before porting what uses it

**D178** (dependency @prisma/adapter-pg): Which crate replaces @prisma/adapter-pg (used by 1 unit)?

> Research it against primary sources into rust/research/@prisma-adapter-pg.md before porting what uses it

**D179** (dependency @react-native-vector-icons/material-design-icons): Which crate replaces @react-native-vector-icons/material-design-icons (used by 1 unit)?

> Research it against primary sources into rust/research/@react-native-vector-icons-material-design-icons.md before porting what uses it

**D180** (dependency @sentry/electron): Which crate replaces @sentry/electron (used by 1 unit)?

> Research it against primary sources into rust/research/@sentry-electron.md before porting what uses it

**D181** (dependency @sentry/node): Which crate replaces @sentry/node (used by 1 unit)?

> Research it against primary sources into rust/research/@sentry-node.md before porting what uses it

**D182** (dependency @sentry/react): Which crate replaces @sentry/react (used by 1 unit)?

> Research it against primary sources into rust/research/@sentry-react.md before porting what uses it

**D183** (dependency @sentry/react-native): Which crate replaces @sentry/react-native (used by 1 unit)?

> Research it against primary sources into rust/research/@sentry-react-native.md before porting what uses it

**D184** (dependency @simplewebauthn/browser): Which crate replaces @simplewebauthn/browser (used by 1 unit)?

> Research it against primary sources into rust/research/@simplewebauthn-browser.md before porting what uses it

**D185** (dependency @stripe/link-sdk): Which crate replaces @stripe/link-sdk (used by 1 unit)?

> Research it against primary sources into rust/research/@stripe-link-sdk.md before porting what uses it

**D186** (dependency @tanstack/query-core): Which crate replaces @tanstack/query-core (used by 1 unit)?

> Research it against primary sources into rust/research/@tanstack-query-core.md before porting what uses it

**D187** (dependency @testcontainers/postgresql): Which crate replaces @testcontainers/postgresql (used by 1 unit)?

> Research it against primary sources into rust/research/@testcontainers-postgresql.md before porting what uses it

**D188** (dependency @vercel/functions): Which crate replaces @vercel/functions (used by 1 unit)?

> Research it against primary sources into rust/research/@vercel-functions.md before porting what uses it

**D189** (dependency chat): Which crate replaces chat (used by 1 unit)?

> Research it against primary sources into rust/research/chat.md before porting what uses it

**D190** (dependency chat-adapter-sendblue): Which crate replaces chat-adapter-sendblue (used by 1 unit)?

> Research it against primary sources into rust/research/chat-adapter-sendblue.md before porting what uses it

**D191** (dependency clsx): Which crate replaces clsx (used by 1 unit)?

> Research it against primary sources into rust/research/clsx.md before porting what uses it

**D192** (dependency cmdk): Which crate replaces cmdk (used by 1 unit)?

> Research it against primary sources into rust/research/cmdk.md before porting what uses it

**D193** (dependency d3-dsv): Which crate replaces d3-dsv (used by 1 unit)?

> Research it against primary sources into rust/research/d3-dsv.md before porting what uses it

**D194** (dependency dockerode): Which crate replaces dockerode (used by 1 unit)?

> Research it against primary sources into rust/research/dockerode.md before porting what uses it

**D195** (dependency electron-updater): Which crate replaces electron-updater (used by 1 unit)?

> Research it against primary sources into rust/research/electron-updater.md before porting what uses it

**D196** (dependency expo-apple-authentication): Which crate replaces expo-apple-authentication (used by 1 unit)?

> Research it against primary sources into rust/research/expo-apple-authentication.md before porting what uses it

**D197** (dependency expo-calendar): Which crate replaces expo-calendar (used by 1 unit)?

> Research it against primary sources into rust/research/expo-calendar.md before porting what uses it

**D198** (dependency expo-constants): Which crate replaces expo-constants (used by 1 unit)?

> Research it against primary sources into rust/research/expo-constants.md before porting what uses it

**D199** (dependency expo-font): Which crate replaces expo-font (used by 1 unit)?

> Research it against primary sources into rust/research/expo-font.md before porting what uses it

**D200** (dependency expo-haptics): Which crate replaces expo-haptics (used by 1 unit)?

> Research it against primary sources into rust/research/expo-haptics.md before porting what uses it

**D201** (dependency expo-image-manipulator): Which crate replaces expo-image-manipulator (used by 1 unit)?

> Research it against primary sources into rust/research/expo-image-manipulator.md before porting what uses it

**D202** (dependency expo-image-picker): Which crate replaces expo-image-picker (used by 1 unit)?

> Research it against primary sources into rust/research/expo-image-picker.md before porting what uses it

**D203** (dependency expo-keep-awake): Which crate replaces expo-keep-awake (used by 1 unit)?

> Research it against primary sources into rust/research/expo-keep-awake.md before porting what uses it

**D204** (dependency expo-localization): Which crate replaces expo-localization (used by 1 unit)?

> Research it against primary sources into rust/research/expo-localization.md before porting what uses it

**D205** (dependency expo-media-library): Which crate replaces expo-media-library (used by 1 unit)?

> Research it against primary sources into rust/research/expo-media-library.md before porting what uses it

**D206** (dependency expo-modules-core): Which crate replaces expo-modules-core (used by 1 unit)?

> Research it against primary sources into rust/research/expo-modules-core.md before porting what uses it

**D207** (dependency expo-sharing): Which crate replaces expo-sharing (used by 1 unit)?

> Research it against primary sources into rust/research/expo-sharing.md before porting what uses it

**D208** (dependency expo-speech-recognition): Which crate replaces expo-speech-recognition (used by 1 unit)?

> Research it against primary sources into rust/research/expo-speech-recognition.md before porting what uses it

**D209** (dependency expo-status-bar): Which crate replaces expo-status-bar (used by 1 unit)?

> Research it against primary sources into rust/research/expo-status-bar.md before porting what uses it

**D210** (dependency expo-store-review): Which crate replaces expo-store-review (used by 1 unit)?

> Research it against primary sources into rust/research/expo-store-review.md before porting what uses it

**D211** (dependency expo-symbols): Which crate replaces expo-symbols (used by 1 unit)?

> Research it against primary sources into rust/research/expo-symbols.md before porting what uses it

**D212** (dependency expo-video): Which crate replaces expo-video (used by 1 unit)?

> Research it against primary sources into rust/research/expo-video.md before porting what uses it

**D213** (dependency fast-check): Which crate replaces fast-check (used by 1 unit)?

> Research it against primary sources into rust/research/fast-check.md before porting what uses it

**D214** (dependency graphile-worker): Which crate replaces graphile-worker (used by 1 unit)?

> Research it against primary sources into rust/research/graphile-worker.md before porting what uses it

**D215** (dependency hast-util-to-text): Which crate replaces hast-util-to-text (used by 1 unit)?

> Research it against primary sources into rust/research/hast-util-to-text.md before porting what uses it

**D216** (dependency input-otp): Which crate replaces input-otp (used by 1 unit)?

> Research it against primary sources into rust/research/input-otp.md before porting what uses it

**D217** (dependency jsdom): Which crate replaces jsdom (used by 1 unit)?

> Research it against primary sources into rust/research/jsdom.md before porting what uses it

**D218** (dependency jsonrepair): Which crate replaces jsonrepair (used by 1 unit)?

> Research it against primary sources into rust/research/jsonrepair.md before porting what uses it

**D219** (dependency koffi): Which crate replaces koffi (used by 1 unit)?

> Research it against primary sources into rust/research/koffi.md before porting what uses it

**D220** (dependency linkify-it): Which crate replaces linkify-it (used by 1 unit)?

> Research it against primary sources into rust/research/linkify-it.md before porting what uses it

**D221** (dependency mailauth): Which crate replaces mailauth (used by 1 unit)?

> Research it against primary sources into rust/research/mailauth.md before porting what uses it

**D222** (dependency mdast-util-to-hast): Which crate replaces mdast-util-to-hast (used by 1 unit)?

> Research it against primary sources into rust/research/mdast-util-to-hast.md before porting what uses it

**D223** (dependency mppx): Which crate replaces mppx (used by 1 unit)?

> Research it against primary sources into rust/research/mppx.md before porting what uses it

**D224** (dependency next): Which crate replaces next (used by 1 unit)?

> Research it against primary sources into rust/research/next.md before porting what uses it

**D225** (dependency nodemailer): Which crate replaces nodemailer (used by 1 unit)?

> Research it against primary sources into rust/research/nodemailer.md before porting what uses it

**D226** (dependency novita-sandbox): Which crate replaces novita-sandbox (used by 1 unit)?

> Research it against primary sources into rust/research/novita-sandbox.md before porting what uses it

**D227** (dependency pngjs): Which crate replaces pngjs (used by 1 unit)?

> Research it against primary sources into rust/research/pngjs.md before porting what uses it

**D228** (dependency postal-mime): Which crate replaces postal-mime (used by 1 unit)?

> Research it against primary sources into rust/research/postal-mime.md before porting what uses it

**D229** (dependency posthog-js): Which crate replaces posthog-js (used by 1 unit)?

> Research it against primary sources into rust/research/posthog-js.md before porting what uses it

**D230** (dependency prism-react-renderer): Which crate replaces prism-react-renderer (used by 1 unit)?

> Research it against primary sources into rust/research/prism-react-renderer.md before porting what uses it

**D231** (dependency railway): Which crate replaces railway (used by 1 unit)?

> Research it against primary sources into rust/research/railway.md before porting what uses it

**D232** (dependency react-markdown): Which crate replaces react-markdown (used by 1 unit)?

> Research it against primary sources into rust/research/react-markdown.md before porting what uses it

**D233** (dependency react-native-enriched-markdown): Which crate replaces react-native-enriched-markdown (used by 1 unit)?

> Research it against primary sources into rust/research/react-native-enriched-markdown.md before porting what uses it

**D234** (dependency react-native-passkeys): Which crate replaces react-native-passkeys (used by 1 unit)?

> Research it against primary sources into rust/research/react-native-passkeys.md before porting what uses it

**D235** (dependency react-native-screens): Which crate replaces react-native-screens (used by 1 unit)?

> Research it against primary sources into rust/research/react-native-screens.md before porting what uses it

**D236** (dependency remark-breaks): Which crate replaces remark-breaks (used by 1 unit)?

> Research it against primary sources into rust/research/remark-breaks.md before porting what uses it

**D237** (dependency shell-quote): Which crate replaces shell-quote (used by 1 unit)?

> Research it against primary sources into rust/research/shell-quote.md before porting what uses it

**D238** (dependency sonner): Which crate replaces sonner (used by 1 unit)?

> Research it against primary sources into rust/research/sonner.md before porting what uses it

**D239** (dependency tailwind-merge): Which crate replaces tailwind-merge (used by 1 unit)?

> Research it against primary sources into rust/research/tailwind-merge.md before porting what uses it

**D240** (dependency typebox): Which crate replaces typebox (used by 1 unit)?

> Research it against primary sources into rust/research/typebox.md before porting what uses it

**D241** (dependency unicode-segmenter): Which crate replaces unicode-segmenter (used by 1 unit)?

> Research it against primary sources into rust/research/unicode-segmenter.md before porting what uses it

**D242** (dependency @astrojs/markdown-satteri): Which crate replaces @astrojs/markdown-satteri (declared, no unit imports it)?

> Research it against primary sources into rust/research/@astrojs-markdown-satteri.md before porting what uses it

**D243** (dependency @astrojs/react): Which crate replaces @astrojs/react (declared, no unit imports it)?

> Research it against primary sources into rust/research/@astrojs-react.md before porting what uses it

**D244** (dependency @astrojs/sitemap): Which crate replaces @astrojs/sitemap (declared, no unit imports it)?

> Research it against primary sources into rust/research/@astrojs-sitemap.md before porting what uses it

**D245** (dependency @babel/core): Which crate replaces @babel/core (declared, no unit imports it)?

> Research it against primary sources into rust/research/@babel-core.md before porting what uses it

**D246** (dependency @earendil-works/pi-telemetry): Which crate replaces @earendil-works/pi-telemetry (declared, no unit imports it)?

> Research it against primary sources into rust/research/@earendil-works-pi-telemetry.md before porting what uses it

**D247** (dependency @expo/metro-runtime): Which crate replaces @expo/metro-runtime (declared, no unit imports it)?

> Research it against primary sources into rust/research/@expo-metro-runtime.md before porting what uses it

**D248** (dependency @gsap/react): Which crate replaces @gsap/react (declared, no unit imports it)?

> Research it against primary sources into rust/research/@gsap-react.md before porting what uses it

**D249** (dependency @hookform/resolvers): Which crate replaces @hookform/resolvers (declared, no unit imports it)?

> Research it against primary sources into rust/research/@hookform-resolvers.md before porting what uses it

**D250** (dependency @libsql/client): Which crate replaces @libsql/client (declared, no unit imports it)?

> Research it against primary sources into rust/research/@libsql-client.md before porting what uses it

**D251** (dependency @lingui/babel-plugin-lingui-macro): Which crate replaces @lingui/babel-plugin-lingui-macro (declared, no unit imports it)?

> Research it against primary sources into rust/research/@lingui-babel-plugin-lingui-macro.md before porting what uses it

**D252** (dependency @lingui/conf): Which crate replaces @lingui/conf (declared, no unit imports it)?

> Research it against primary sources into rust/research/@lingui-conf.md before porting what uses it

**D253** (dependency @lingui/format-po): Which crate replaces @lingui/format-po (declared, no unit imports it)?

> Research it against primary sources into rust/research/@lingui-format-po.md before porting what uses it

**D254** (dependency @lingui/vite-plugin): Which crate replaces @lingui/vite-plugin (declared, no unit imports it)?

> Research it against primary sources into rust/research/@lingui-vite-plugin.md before porting what uses it

**D255** (dependency @rolldown/plugin-babel): Which crate replaces @rolldown/plugin-babel (declared, no unit imports it)?

> Research it against primary sources into rust/research/@rolldown-plugin-babel.md before porting what uses it

**D256** (dependency @supabase/ssr): Which crate replaces @supabase/ssr (declared, no unit imports it)?

> Research it against primary sources into rust/research/@supabase-ssr.md before porting what uses it

**D257** (dependency @supabase/supabase-js): Which crate replaces @supabase/supabase-js (declared, no unit imports it)?

> Research it against primary sources into rust/research/@supabase-supabase-js.md before porting what uses it

**D258** (dependency @tailwindcss/vite): Which crate replaces @tailwindcss/vite (declared, no unit imports it)?

> Research it against primary sources into rust/research/@tailwindcss-vite.md before porting what uses it

**D259** (dependency @vitejs/plugin-react): Which crate replaces @vitejs/plugin-react (declared, no unit imports it)?

> Research it against primary sources into rust/research/@vitejs-plugin-react.md before porting what uses it

**D260** (dependency astro): Which crate replaces astro (declared, no unit imports it)?

> Research it against primary sources into rust/research/astro.md before porting what uses it

**D261** (dependency chrome-launcher): Which crate replaces chrome-launcher (declared, no unit imports it)?

> Research it against primary sources into rust/research/chrome-launcher.md before porting what uses it

**D262** (dependency expo-linking): Which crate replaces expo-linking (declared, no unit imports it)?

> Research it against primary sources into rust/research/expo-linking.md before porting what uses it

**D263** (dependency gsap): Which crate replaces gsap (declared, no unit imports it)?

> Research it against primary sources into rust/research/gsap.md before porting what uses it

**D264** (dependency lighthouse): Which crate replaces lighthouse (declared, no unit imports it)?

> Research it against primary sources into rust/research/lighthouse.md before porting what uses it

**D265** (dependency motion): Which crate replaces motion (declared, no unit imports it)?

> Research it against primary sources into rust/research/motion.md before porting what uses it

**D266** (dependency pa11y): Which crate replaces pa11y (declared, no unit imports it)?

> Research it against primary sources into rust/research/pa11y.md before porting what uses it

**D267** (dependency prisma): Which crate replaces prisma (declared, no unit imports it)?

> Research it against primary sources into rust/research/prisma.md before porting what uses it

**D268** (dependency radix-ui): Which crate replaces radix-ui (declared, no unit imports it)?

> Research it against primary sources into rust/research/radix-ui.md before porting what uses it

**D269** (dependency react): Which crate replaces react (declared, no unit imports it)?

> Research it against primary sources into rust/research/react.md before porting what uses it

**D270** (dependency react-hook-form): Which crate replaces react-hook-form (declared, no unit imports it)?

> Research it against primary sources into rust/research/react-hook-form.md before porting what uses it

**D271** (dependency react-native-web): Which crate replaces react-native-web (declared, no unit imports it)?

> Research it against primary sources into rust/research/react-native-web.md before porting what uses it

**D272** (dependency react-router): Which crate replaces react-router (declared, no unit imports it)?

> Research it against primary sources into rust/research/react-router.md before porting what uses it

**D273** (dependency recharts): Which crate replaces recharts (declared, no unit imports it)?

> Research it against primary sources into rust/research/recharts.md before porting what uses it

**D274** (dependency sendblue): Which crate replaces sendblue (declared, no unit imports it)?

> Research it against primary sources into rust/research/sendblue.md before porting what uses it

**D275** (dependency tailwind-variants): Which crate replaces tailwind-variants (declared, no unit imports it)?

> Research it against primary sources into rust/research/tailwind-variants.md before porting what uses it

**D276** (dependency tailwindcss): Which crate replaces tailwindcss (declared, no unit imports it)?

> Research it against primary sources into rust/research/tailwindcss.md before porting what uses it

**D277** (dependency tw-animate-css): Which crate replaces tw-animate-css (declared, no unit imports it)?

> Research it against primary sources into rust/research/tw-animate-css.md before porting what uses it

**D278** (dependency zod): zod maps to serde, garde only in part (used by 28 units; Schemas become types plus validation; error messages will differ). Use it?

> Use serde, garde, and record cases for the behavior it does not cover

**D279** (dependency hono): hono maps to axum only in part (used by 7 units; Middleware ports by hand). Use it?

> Use axum, and record cases for the behavior it does not cover

**D280** (dependency yaml): yaml maps to saphyr, serde_yaml_ng only in part (used by 5 units; Parsing is covered. No crate rewrites YAML while keeping comments and layout). Use it?

> Use saphyr, serde_yaml_ng, and record cases for the behavior it does not cover

**D281** (dependency @prisma/client): @prisma/client maps to sqlx, diesel, sea-orm only in part (declared, no unit imports it; an ORM's dynamic queries need redesign). Use it?

> Use sqlx, diesel, sea-orm, and record cases for the behavior it does not cover

**D282** (dependency date-fns): date-fns maps to jiff only in part (declared, no unit imports it; Format tokens, lenient non-ISO parsing, locales and (moment, dayjs) mutability differ from jiff: port the calls you use and test them). Use it?

> Use jiff, and record cases for the behavior it does not cover

**D283** (dependency playwright-core): playwright-core maps to chromiumoxide only in part (declared, no unit imports it; drives Chrome over CDP; the page API differs). Use it?

> Use chromiumoxide, and record cases for the behavior it does not cover

**D284** (tangled units): apps/www/src/demo.ts, apps/www/src/i18n/, apps/www/src/marketing-site.ts import each other (8344 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D285** (tangled units): packages/contracts/src/account/, packages/contracts/src/artifacts/, packages/contracts/src/billing/, packages/contracts/src/bot-access/, packages/contracts/src/bots/, packages/contracts/src/clients/, packages/contracts/src/computers/, packages/contracts/src/integrations/, packages/contracts/src/models/, packages/contracts/src/routines/, packages/contracts/src/rpc/, packages/contracts/src/skills/, packages/contracts/src/spaces/, packages/contracts/src/threads/ import each other (10436 lines). Port them as one piece?

> Yes: one piece in wave 2, no glue between its parts

**D286** (tangled units): packages/core/src/asks/, packages/core/src/avatars/, packages/core/src/bots/, packages/core/src/calls/, packages/core/src/integrations/, packages/core/src/messages/, packages/core/src/messaging/, packages/core/src/models/, packages/core/src/primitives/, packages/core/src/runs/, packages/core/src/threads/ import each other (14952 lines). Port them as one piece?

> Yes: one piece in wave 4, no glue between its parts

**D287** (tangled units): infra/updater/src/index.ts, infra/updater/src/runtime-state.ts, infra/updater/src/schedule.ts import each other (1380 lines). Port them as one piece?

> Yes: one piece in wave 9, no glue between its parts

**D288** (tangled units): packages/db/src/account/, packages/db/src/billing/, packages/db/src/bots/, packages/db/src/computers/, packages/db/src/database/, packages/db/src/encryption/, packages/db/src/history/, packages/db/src/pages/, packages/db/src/runs/, packages/db/src/spaces/, packages/db/src/threads/ import each other (18000 lines). Port them as one piece?

> Yes: one piece in wave 9, no glue between its parts

**D289** (tangled units): packages/adapters/src/approvals/, packages/adapters/src/billing/, packages/adapters/src/bots/, packages/adapters/src/browser/, packages/adapters/src/calls/, packages/adapters/src/cli-models/, packages/adapters/src/cloud-agents/, packages/adapters/src/computers/, packages/adapters/src/computers/host/, packages/adapters/src/computers/sandbox/, packages/adapters/src/computers/screens/, packages/adapters/src/integrations/, packages/adapters/src/mcp/, packages/adapters/src/media/, packages/adapters/src/memory/, packages/adapters/src/messaging/, packages/adapters/src/messaging/intake/, packages/adapters/src/messaging/team-chat/, packages/adapters/src/model-credits/, packages/adapters/src/models/, packages/adapters/src/models/credits/, packages/adapters/src/models/endpoints/, packages/adapters/src/network/, packages/adapters/src/notifications/, packages/adapters/src/pages/, packages/adapters/src/payments/, packages/adapters/src/personal-calendar/, packages/adapters/src/providers/agent-cli/antigravity/, packages/adapters/src/providers/agent-cli/opencode/, packages/adapters/src/providers/browser/lightpanda/, packages/adapters/src/providers/cli-model/claude-code/, packages/adapters/src/providers/cloud-agent/cursor/, packages/adapters/src/providers/cloud-agent/t3code/, packages/adapters/src/providers/component-discovery/21st/, packages/adapters/src/providers/computer/boat/, packages/adapters/src/providers/computer/boxd/, packages/adapters/src/providers/computer/createos/, packages/adapters/src/providers/computer/daytona/, packages/adapters/src/providers/computer/desktop/, packages/adapters/src/providers/computer/docker/, packages/adapters/src/providers/computer/e2b/, packages/adapters/src/providers/computer/fake/, packages/adapters/src/providers/computer/incus/, packages/adapters/src/providers/computer/instabox/, packages/adapters/src/providers/computer/kubernetes/, packages/adapters/src/providers/computer/local-vm/, packages/adapters/src/providers/computer/none/, packages/adapters/src/providers/computer/novita/, packages/adapters/src/providers/computer/railway/, packages/adapters/src/providers/computer/wuying/, packages/adapters/src/providers/decision/openrouter/, packages/adapters/src/providers/decision/typesafe/, packages/adapters/src/providers/integration/composio/, packages/adapters/src/providers/integration/pipedream/, packages/adapters/src/providers/media/freellmapi/, packages/adapters/src/providers/media/openai/, packages/adapters/src/providers/media/openrouter/, packages/adapters/src/providers/media/pollinations/, packages/adapters/src/providers/memory/hindsight/, packages/adapters/src/providers/memory/honcho/, packages/adapters/src/providers/memory/mnemoverse/, packages/adapters/src/providers/memory/serenity/, packages/adapters/src/providers/memory/supermemory/, packages/adapters/src/providers/messaging/lark/, packages/adapters/src/providers/messaging/photon/, packages/adapters/src/providers/messaging/sendblue/, packages/adapters/src/providers/messaging/slack/, packages/adapters/src/providers/messaging/teams/, packages/adapters/src/providers/messaging/telegram/, packages/adapters/src/providers/messaging/whatsapp/, packages/adapters/src/providers/object-storage/azure-blob/, packages/adapters/src/providers/object-storage/s3/, packages/adapters/src/providers/paid-service/treg/, packages/adapters/src/providers/secret-store/infisical/, packages/adapters/src/providers/site-check/lighthouse/, packages/adapters/src/providers/site-check/pa11y/, packages/adapters/src/providers/site-check/playwright/, packages/adapters/src/providers/voice/cartesia/, packages/adapters/src/providers/voice/elevenlabs/, packages/adapters/src/providers/voice/fish-audio/, packages/adapters/src/providers/voice/macos/, packages/adapters/src/providers/voice/openai-compatible/, packages/adapters/src/providers/voice/openai/, packages/adapters/src/providers/voice/openrouter/, packages/adapters/src/providers/voice/scripted/, packages/adapters/src/providers/voice/xai/, packages/adapters/src/providers/web/fake/, packages/adapters/src/providers/web/keenable/, packages/adapters/src/providers/web/keyless-http/, packages/adapters/src/providers/web/parallel/, packages/adapters/src/routines/, packages/adapters/src/runs/assembly/, packages/adapters/src/runs/executor/, packages/adapters/src/runs/lifecycle/, packages/adapters/src/runs/tools/, packages/adapters/src/runs/turn/, packages/adapters/src/runs/wakeups/, packages/adapters/src/runtime/, packages/adapters/src/runtime/acp/, packages/adapters/src/runtime/context/, packages/adapters/src/runtime/pi/, packages/adapters/src/runtime/pi/models/, packages/adapters/src/runtime/pi/stream/, packages/adapters/src/runtime/pi/tools/, packages/adapters/src/runtime/pi/usage/, packages/adapters/src/secrets/, packages/adapters/src/secrets/vault/, packages/adapters/src/server/, packages/adapters/src/storage/, packages/adapters/src/tasks/, packages/adapters/src/tools/, packages/adapters/src/voice/, packages/adapters/src/web-projects/, packages/adapters/src/web/ import each other (147527 lines). Port them as one piece?

> Yes: one piece in wave 14, no glue between its parts

**D290** (tangled units): apps/desktop/src/main/, apps/desktop/src/main/auth/, apps/desktop/src/main/ipc/, apps/desktop/src/main/setup/, apps/desktop/src/main/system/, apps/desktop/src/main/this-computer/, apps/desktop/src/main/updates/, apps/desktop/src/main/windows/ import each other (8697 lines). Port them as one piece?

> Yes: one piece in wave 15, no glue between its parts

**D291** (tangled units): apps/api/src/account/, apps/api/src/auth/, apps/api/src/billing/, apps/api/src/bot-access/, apps/api/src/bots/, apps/api/src/calls/, apps/api/src/computers/, apps/api/src/content/, apps/api/src/email/, apps/api/src/env.ts, apps/api/src/http/, apps/api/src/integrations/, apps/api/src/meetings/, apps/api/src/meetings/calendar/, apps/api/src/messaging/, apps/api/src/models/, apps/api/src/router.ts, apps/api/src/routes/, apps/api/src/routines/, apps/api/src/rpc-errors.ts, apps/api/src/telemetry/, apps/api/src/threads/, apps/api/src/voice/, apps/api/src/webhooks/ import each other (37323 lines). Port them as one piece?

> Yes: one piece in wave 18, no glue between its parts

**D292** (tangled units): packages/testkit/src/evals/, packages/testkit/src/evals/suites/ import each other (12603 lines). Port them as one piece?

> Yes: one piece in wave 18, no glue between its parts

