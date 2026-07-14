use crate::app::SortColumn;
use crate::signal::Sig;

/// Everything the app can be asked to do. Events are translated into these so
/// keybindings stay separate from behaviour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Quit,
    Tick,
    Refresh,
    TogglePause,

    SelectNext,
    SelectPrev,
    SelectFirst,
    SelectLast,
    PageDown,
    PageUp,

    EnterSearch,
    SearchInput(char),
    SearchBackspace,
    ClearSearch,

    OpenSort,
    SetSort(SortColumn),
    ToggleSortDirection,

    OpenDetails,
    OpenHelp,
    CloseDialog,

    /// Ask for confirmation before signalling the selected process.
    RequestSignal(Sig),
    ConfirmSignal,
}
