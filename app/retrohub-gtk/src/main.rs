#[cfg(feature = "gui")]
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, FileChooserAction, FileChooserNative,
    HeaderBar, Label, ListBox, Orientation, ResponseType, ScrolledWindow, prelude::*,
};

#[cfg(feature = "gui")]
fn main() {
    let app = Application::builder()
        .application_id("org.retrohub.RetroHub")
        .build();
    app.connect_activate(build_ui);
    app.run();
}
#[cfg(feature = "gui")]
fn build_ui(app: &Application) {
    let page = GtkBox::new(Orientation::Vertical, 16);
    page.set_margin_top(24);
    page.set_margin_bottom(24);
    page.set_margin_start(24);
    page.set_margin_end(24);
    let title = Label::new(Some("Votre bibliothèque rétro"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    let status = Label::new(Some(
        "Ajoutez un dossier de jeu pour l’analyser passivement.",
    ));
    status.set_xalign(0.0);
    status.set_wrap(true);
    let add = Button::with_label("Ajouter un jeu");
    add.add_css_class("suggested-action");
    add.set_tooltip_text(Some(
        "Choisir un dossier à analyser sans exécuter son contenu",
    ));
    let results = ListBox::new();
    results.set_accessible_role(gtk::AccessibleRole::List);
    page.append(&title);
    page.append(&status);
    page.append(&add);
    page.append(
        &ScrolledWindow::builder()
            .vexpand(true)
            .child(&results)
            .build(),
    );
    let window = ApplicationWindow::builder()
        .application(app)
        .title("RetroHub")
        .default_width(960)
        .default_height(640)
        .child(&page)
        .build();
    let header = HeaderBar::new();
    header.set_title_widget(Some(&Label::new(Some("RetroHub"))));
    window.set_titlebar(Some(&header));
    let weak = window.downgrade();
    add.connect_clicked(move |_| {
        let Some(window) = weak.upgrade() else { return };
        let dialog = FileChooserNative::new(
            Some("Ajouter un dossier de jeu"),
            Some(&window),
            FileChooserAction::SelectFolder,
            Some("Analyser"),
            Some("Annuler"),
        );
        let status = status.clone();
        let results = results.clone();
        dialog.connect_response(move |d, response| {
            if response == ResponseType::Accept {
                if let Some(file) = d.file() {
                    if let Some(path) = file.path() {
                        status.set_text(&format!("Analyse de {}…", path.display()));
                        match retrohub_detector::scan_directory(&path) {
                            Ok(r) => {
                                status
                                    .set_text("Analyse terminée — aucun fichier n’a été exécuté.");
                                let row = Label::new(Some(&format!(
                                    "{} — {} fichiers, {} exécutables, {} installateurs",
                                    r.root.display(),
                                    r.file_count,
                                    r.executables.len(),
                                    r.installers.len()
                                )));
                                row.set_xalign(0.0);
                                row.set_margin_top(12);
                                row.set_margin_bottom(12);
                                row.set_margin_start(12);
                                row.set_margin_end(12);
                                results.append(&row);
                            }
                            Err(e) => {
                                status.set_text(&format!("Impossible d’analyser ce dossier : {e}"))
                            }
                        }
                    }
                }
            }
        });
        dialog.show();
    });
    window.present();
}
#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!(
        "RetroHub GTK was built without GTK support. Install libgtk-4-dev and rebuild with --features gui."
    );
}
