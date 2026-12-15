use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct SearchState {
    loading: bool,
    results: Vec<String>,
}

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = signal(SearchState {
        loading: false,
        results: Vec::new(),
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new(),
                }
            } else {
                SearchState {
                    loading: true,
                    results: Vec::new(),
                }
            }
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                SearchState {
                    loading: false,
                    results: Vec::new