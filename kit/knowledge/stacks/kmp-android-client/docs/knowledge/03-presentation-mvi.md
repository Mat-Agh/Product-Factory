# Presentation: MVI

**Status:** Active
**Last updated:** 2026-10-20

## Page layout

```text
presentation/component/page/<page>/
  screen/<Page>Screen.kt
  screen/<Page>ScreenViewModel.kt
  state/<Page>ScreenState.kt
  action/<Page>ScreenAction.kt
  action/<Page>ScreenActionHandler.kt
  event/<Page>ScreenEvent.kt
  event/<Page>ScreenEventHandler.kt
```

## Contract

| Type | Role |
|---|---|
| `State` | An immutable data class; the single source of what the screen shows |
| `Action` | A sealed interface of user intents |
| `Event` | A sealed interface of one-off effects (navigation, errors, toasts) on a `SharedFlow` |
| `ViewModel` | Reduces actions into state, calls use cases, emits events; never holds DTOs |
| `Screen` (caller) | Collects state with lifecycle, wires ViewModel/handlers, forwards state/actions to drawing composable |
| `Screen` (drawing) | `private` composable that renders the visual UI from state and emits actions; tested by previews |

### Dual Screen Composable Pattern

Every screen page file must implement the dual-function composable structure:
1. **Middleware / Caller Composable**: Public/internal entry point for navigation. Collects state with lifecycle, binds ViewModel action handlers and event listeners, and passes state down. It does **not** draw UI and does **not** have a preview.
2. **Drawing Composable**: `private` composable with the identical function name taking `(state: <Page>ScreenState, onAction: (<Page>ScreenAction) -> Unit)`. Renders all visual components.
3. **Previews**: Every drawing composable must have dual-locale/theme previews (`@PreviewDarkEn` and `@PreviewLightFa`), with function names ending in `Preview` (e.g., `<Page>ScreenDarkEnPreview`).

```kotlin
@Composable
fun LoginScreen(
    onAuthenticated: () -> Unit,
    viewModel: LoginScreenViewModel = koinViewModel(),
) {
    val state by viewModel.screenState.collectAsStateWithLifecycle()

    LoginScreenActionHandler(onAction = viewModel::onScreenAction) { onAction ->
        LoginScreenEventHandler(
            eventFlow = viewModel.screenEvent,
            onEvent = { event ->
                if (event is LoginScreenEvent.Authenticated) onAuthenticated()
            },
        ) {
            LoginScreen(
                state = state,
                onAction = onAction,
            )
        }
    }
}

@Composable
private fun LoginScreen(
    state: LoginScreenState,
    onAction: (LoginScreenAction) -> Unit,
) {
    val locale = LocalAppLocale.current
    Surface(modifier = Modifier.fillMaxSize()) {
        Column {
            Text(text = DariaStrings.authPhoneLoginTitle(locale))
            // UI elements...
        }
    }
}

@PreviewDarkEn
@Composable
private fun LoginScreenDarkEnPreview() {
    DariaPreviewDarkEn {
        LoginScreen(state = LoginScreenState(), onAction = {})
    }
}

@PreviewLightFa
@Composable
private fun LoginScreenLightFaPreview() {
    DariaPreviewLightFa {
        LoginScreen(state = LoginScreenState(), onAction = {})
    }
}
```

### Component Placement & Design System

- Screen files contain **only** the screen composables and their previews.
- Non-screen components (cards, badges, tables, item rows, form dialogs, bypass panels) must **never** be defined inside the screen file. They must live in `:core:design_system` in their own dedicated files with their own previews.
- Only tightly-coupled extension functions may share a file. All classes, interfaces, and objects must have dedicated files in their appropriate Clean Architecture layer.

### KMP Multiplatform Resource & String Management

- Hardcoding user-facing strings in presentation code is strictly prohibited.
- Do not rely on Android-specific platform resource systems (`R.string`) in `commonMain`.
- Provide a multiplatform localization provider (e.g. `DariaStrings` with `LocalAppLocale`), fully supporting English (LTR) and Persian (RTL) paired keys, dynamic placeholders, and directional text formatting across all supported targets.

```kotlin
internal data class LoginScreenState(
    val email: String = "",
    val password: String = "",
    val isLoading: Boolean = false,
)

internal sealed interface LoginScreenAction {
    data class UpdateEmail(val email: String) : LoginScreenAction
    data class UpdatePassword(val password: String) : LoginScreenAction
    data object Login : LoginScreenAction
}

fun onScreenAction(action: LoginScreenAction) {
    when (action) {
        is LoginScreenAction.UpdateEmail -> _screenState.update { it.copy(email = action.email) }
        is LoginScreenAction.UpdatePassword -> _screenState.update { it.copy(password = action.password) }
        LoginScreenAction.Login -> signIn()
    }
}
```

```mermaid
flowchart LR
  Screen["Screen"] -- "Action" --> VM["ViewModel"]
  VM -- "invoke" --> UC["Use case"]
  UC -- "domain result" --> VM
  VM -- "new State" --> Screen
  VM -- "Event: navigate, error" --> Handler["Event handler"]
  Handler --> Screen
```

## Navigation

- Each feature owns typed navigation keys under `presentation/navigation/` and
  mutates its own stack.
- Cross-feature hops go through shell events, never into another feature's
  navigation host.
- Deep links are validated (IDs, capability state) before navigation.

## States every screen designs

Loading, empty, content, error with retry, unauthorized, offline or stale, and
destructive confirmation. Strings come from localization resources, and layouts
hold up at compact and expanded widths and large font sizes.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Kotlin Multiplatform client](README.md)
- Documentation home: [Product Factory documentation](../../../README.md)
- Agent guide: [AGENTS.md](../../../../AGENTS.md)
<!-- documentation-routing:end -->
