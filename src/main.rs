slint::include_modules!();

use arboard::Clipboard;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;

    let mut clipboard = match Clipboard::new() {
        Ok(clipboard) => clipboard,
        Err(error) => {
            eprintln!("Clipboard initialization failed: {error}");
            return app.run();
        }
    };

    let history = Rc::new(RefCell::new(Vec::<String>::new()));
    let pinned_items = Rc::new(RefCell::new(Vec::<String>::new()));
    let search_query = Rc::new(RefCell::new(String::new()));
    let last_text = Rc::new(RefCell::new(String::new()));

    let history_search = Rc::clone(&history);
    let query_search = Rc::clone(&search_query);

    let app_weak = app.as_weak();
    let app_search = app.as_weak();

    app.on_search_changed(move |query| {
        *query_search.borrow_mut() = query.to_string();

        let query = query_search.borrow().to_lowercase();
        let history = history_search.borrow();

        let items = history
            .iter()
            .filter(|item| item.to_lowercase().contains(&query))
            .cloned()
            .map(SharedString::from)
            .collect::<Vec<_>>();

        if let Some(app) = app_search.upgrade() {
            app.set_clipboard_items(ModelRc::new(VecModel::from(items)));
        }
    });

    app.on_clipboard_selected({
        let last_text = Rc::clone(&last_text);

        move |text| {
            let mut clipboard = match Clipboard::new() {
                Ok(clipboard) => clipboard,
                Err(error) => {
                    eprintln!("Clipboard initialization failed: {error}");
                    return;
                }
            };

            let text = text.to_string();

            if let Err(error) = clipboard.set_text(text.clone()) {
                eprintln!("Clipboard write failed: {error}");
                return;
            }

            *last_text.borrow_mut() = text;
        }
    });

    let history_clear = Rc::clone(&history);
    let query_clear = Rc::clone(&search_query);
    let app_clear = app.as_weak();

    app.on_clear_all_clicked(move || {
        history_clear.borrow_mut().clear();

        query_clear.borrow_mut().clear();

        if let Some(app) = app_clear.upgrade() {
            app.set_clipboard_items(ModelRc::new(VecModel::from(Vec::<SharedString>::new())));
        }
    });

    let pinned_pin = Rc::clone(&pinned_items);
    let history_pin = Rc::clone(&history);
    let app_pin = app.as_weak();

    app.on_pin_clicked(move |text| {
        let text = text.to_string();

        {
            let mut pinned = pinned_pin.borrow_mut();

            if pinned.contains(&text) {
                return;
            }

            pinned.insert(0, text.clone());
        }

        history_pin.borrow_mut().retain(|item| item != &text);

        if let Some(app) = app_pin.upgrade() {
            app.set_pinned_items(to_model(&pinned_pin.borrow()));
        }

        println!("Pinned: {text}");
    });

    let pinned_unpin = Rc::clone(&pinned_items);
    let history_unpin = Rc::clone(&history);
    let app_unpin = app.as_weak();

    app.on_unpin_clicked(move |text| {
        let text = text.to_string();

        pinned_unpin.borrow_mut().retain(|item| item != &text);

        {
            let mut history = history_unpin.borrow_mut();

            if !history.contains(&text) {
                history.insert(0, text.clone());
                /* ChatGPT
                ทำไมต้อง clone()?
                - text เป็น String
                - insert(0, text) ย้าย Ownership ไปให้ history
                - insert(0, text.clone()) ส่งสำเนาเข้าไปแทน ทำให้ text ต้นฉบับยังใช้งานต่อได้
                นี่เป็นหลักการ Ownership ของ Rust 
                                 */
                history.truncate(50);
            }
        }

        if let Some(app) = app_unpin.upgrade() {
            app.set_pinned_items(to_model(&pinned_unpin.borrow()));
        }

        println!("Unpinned: {text}");
    });

    let history_timer = Rc::clone(&history);
    let query_timer = Rc::clone(&search_query);
    let last_text_timer = Rc::clone(&last_text);

    let timer = Timer::default();

    timer.start(TimerMode::Repeated, Duration::from_millis(500), move || {
        let text = match clipboard.get_text() {
            Ok(text) if !text.trim().is_empty() => text,
            _ => return,
        };

        if *last_text_timer.borrow() == text {
            return;
        }

        *last_text_timer.borrow_mut() = text.clone();

        let mut history = history_timer.borrow_mut();

        history.retain(|item| item != &text);

        history.insert(0, text);

        history.truncate(50);

        let query = query_timer.borrow().to_lowercase();

        // Search
        let items = history
            .iter()
            .filter(|item| item.to_lowercase().contains(&query))
            .cloned()
            .map(SharedString::from)
            .collect::<Vec<_>>();

        drop(history);

        if let Some(app) = app_weak.upgrade() {
            app.set_clipboard_items(ModelRc::new(VecModel::from(items)));
        }
    });

    fn to_model(items: &[String]) -> ModelRc<SharedString> {
        ModelRc::new(VecModel::from(
            items
                .iter()
                .cloned()
                .map(SharedString::from)
                .collect::<Vec<_>>(),
        ))
    }

    app.run()
}
