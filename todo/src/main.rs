slint::include_modules!();

use slint::{Model, VecModel};
use std::rc::Rc;

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let tasks = Rc::new(VecModel::<Tasks>::default());
    ui.set_tasks(tasks.clone().into());

    let tasks_for_add = tasks.clone();
    ui.on_add_tasks(move |text| {
        let text = text.trim();

        if !text.is_empty() {
            tasks_for_add.push(Tasks {
                task: text.into(),
                is_done: false,
            })
        }
    });
    let tasks_for_toggle = tasks.clone();

    ui.on_toggle_task(move |index| {
        let Ok(index) = usize::try_from(index) else {
            return;
        };

        if let Some(mut task) = tasks_for_toggle.row_data(index) {
            task.is_done = !task.is_done;
            tasks_for_toggle.set_row_data(index, task);
            if tasks_for_toggle.iter().all(|task| task.is_done) {
                while tasks_for_toggle.row_count() > 0 {
                    tasks_for_toggle.remove(0);
                }
            }
        }
    });
    ui.on_delete_task(move |index| {
        let Ok(index) = usize::try_from(index) else {
            return;
        };
        if index < tasks.row_count() {
            tasks.remove(index);
        }
    });
    ui.run()
}
