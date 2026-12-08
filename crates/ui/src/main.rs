#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    let rt = tokio::runtime::Runtime::new()?;
    let core = Arc::new(rt.block_on(odyssey_core::Ctx::load())?);
    let handle = rt.handle().clone();

    let app = AppWindow::new()?;
    app.set_games(slint::ModelRc::new(slint::VecModel::from(vec![Game {
        id: 1,
        title: "Yo-kai Watch 2 — Spectres Psychiques".into(),
        installed: false,
    }])));
    let weak = app.as_weak();

    app.on_add_dump({
        let (weak, core, handle) = (weak.clone(), core.clone(), handle.clone());
        move || {
            let (weak, core) = (weak.clone(), core.clone());
            handle.spawn(async move {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("Dump 3DS", &["3ds", "cia", "app"])
                    .pick_file()
                    .await
                else {
                    return;
                };

                let msg = match odyssey_core::dump::inspect(file.path()) {
                    Ok(info) => {
                        let tid = info.title_id;
                        match core.register_install(&info, file.path()).await {
                            Ok(_) => format!("Dump accepté — titre {tid:016X}"),
                            Err(e) => format!("Erreur d'enregistrement : {e}"),
                        }
                    }
                    Err(e) => format!("Dump refusé : {e}"),
                };
                let _ = weak.upgrade_in_event_loop(move |ui| ui.set_status(msg.into()));
            });
        }
    });

    app.on_play({
        let (weak, core, handle) = (weak.clone(), core.clone(), handle.clone());
        move |id, online| {
            let (weak, core) = (weak.clone(), core.clone());
            handle.spawn(async move {
                let token = if online { Some("jeton-factice") } else { None };
                if let Err(e) = core.launch(id as i64, token).await {
                    let msg = e.to_string();
                    let _ = weak.upgrade_in_event_loop(move |ui| ui.set_status(msg.into()));
                } else {
                    let _ = weak.upgrade_in_event_loop(|ui| ui.set_status("Lancé".into()));
                }
            });
        }
    });

    app.run()?;
    Ok(())
}