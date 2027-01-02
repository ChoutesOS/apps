// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the window drives: the scanners SANE sees, a preview, a scan that
//! adds a page, and saving the pages. The waiting is done on threads, so
//! the window never stops.

use std::path::{Path, PathBuf};
use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QStringList, QUrl, QVariant};
use tempfile::TempDir;

use crate::document::{Document, Page, format_of};
use crate::kde::translate;
use crate::scanimage::{self, Capabilities, Stop};
use crate::words::{Text, i18nc};

const PREVIEW_DPI: i32 = 75;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qlist.h");
        type QList_QVariant = cxx_qt_lib::QList<cxx_qt_lib::QVariant>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // {id, label} of each scanner
        #[qproperty(QList_QVariant, devices)]
        #[qproperty(bool, searching)]
        #[qproperty(QString, device, READ, WRITE = choose_device, NOTIFY)]
        #[qproperty(bool, color)]
        #[qproperty(i32, resolution)]
        #[qproperty(QString, format)]
        #[qproperty(bool, can_gray, cxx_name = "canGray")]
        // a scan or a preview is running; looking for scanners is not it
        #[qproperty(bool, busy)]
        #[qproperty(QString, task)]
        #[qproperty(QString, message)]
        #[qproperty(bool, message_is_error, cxx_name = "messageIsError")]
        // what the big area shows: the last preview, or a page the person picked
        #[qproperty(QUrl, shown)]
        #[qproperty(QStringList, pages)]
        type ScanController = super::ScanControllerRust;

        #[qinvokable]
        fn choose_device(self: Pin<&mut ScanController>, device: QString);
        /// takes the scanner a command line names, and ignores the rest
        #[qinvokable]
        #[cxx_name = "takeArguments"]
        fn take_arguments(self: Pin<&mut ScanController>, arguments: &QStringList);
        #[qinvokable]
        fn refresh(self: Pin<&mut ScanController>);
        #[qinvokable]
        fn preview(self: Pin<&mut ScanController>);
        #[qinvokable]
        fn scan(self: Pin<&mut ScanController>);
        #[qinvokable]
        fn cancel(self: Pin<&mut ScanController>);
        #[qinvokable]
        #[cxx_name = "showPage"]
        fn show_page(self: Pin<&mut ScanController>, index: i32);
        #[qinvokable]
        #[cxx_name = "removePage"]
        fn remove_page(self: Pin<&mut ScanController>, index: i32);
        #[qinvokable]
        #[cxx_name = "clearPages"]
        fn clear_pages(self: Pin<&mut ScanController>);
        /// saves to a file: URL in the format the file name ends with; the
        /// message says how it went
        #[qinvokable]
        #[cxx_name = "saveTo"]
        fn save_to(self: Pin<&mut ScanController>, file: &QUrl);
        #[qinvokable]
        #[cxx_name = "dismissMessage"]
        fn dismiss_message(self: Pin<&mut ScanController>);
    }

    impl cxx_qt::Threading for ScanController {}
}

pub struct ScanControllerRust {
    devices: QList<QVariant>,
    searching: bool,
    device: QString,
    color: bool,
    resolution: i32,
    format: QString,
    can_gray: bool,
    busy: bool,
    task: QString,
    message: QString,
    message_is_error: bool,
    shown: QUrl,
    pages: QStringList,

    capabilities: Capabilities,
    document: Document,
    running: Option<Stop>,
    stopped: bool,
    previews: Option<TempDir>,
    preview_serial: u32,
}

impl Default for ScanControllerRust {
    fn default() -> Self {
        Self {
            devices: QList::default(),
            searching: false,
            device: QString::default(),
            color: true,
            resolution: 300,
            format: "pdf".into(),
            can_gray: true,
            busy: false,
            task: QString::default(),
            message: QString::default(),
            message_is_error: false,
            shown: QUrl::default(),
            pages: QStringList::default(),
            capabilities: Capabilities::default(),
            document: Document::default(),
            running: None,
            stopped: false,
            previews: None,
            preview_serial: 0,
        }
    }
}

fn url_of(file: &Path) -> QUrl {
    QUrl::from_local_file(&QString::from(&*file.to_string_lossy()))
}

impl ffi::ScanController {
    fn say(mut self: Pin<&mut Self>, text: &Text, is_error: bool) {
        self.as_mut().set_message_is_error(is_error);
        self.set_message(translate(text));
    }

    fn dismiss_message(self: Pin<&mut Self>) {
        self.set_message(QString::default());
    }

    fn take_arguments(self: Pin<&mut Self>, arguments: &QStringList) {
        let arguments: Vec<String> = arguments.iter().skip(1).map(String::from).collect();
        if let Ok(Some(device)) = scanimage::device_argument(&arguments) {
            self.choose_device(device.into());
        }
    }

    fn refresh(mut self: Pin<&mut Self>) {
        if self.searching {
            return;
        }
        self.as_mut().set_searching(true);
        let window = self.qt_thread();
        std::thread::spawn(move || {
            let found =
                scanimage::parse_devices(&scanimage::ask(scanimage::PROGRAM, &["-L".into()]));
            // refused only when the window is gone, here and below
            _ = window.queue(move |mut scan| {
                let mut devices = QList::<QVariant>::default();
                for device in &found {
                    let mut entry = QMap::<QMapPair_QString_QVariant>::default();
                    entry.insert("id".into(), QVariant::from(&QString::from(&device.id)));
                    entry.insert(
                        "label".into(),
                        QVariant::from(&QString::from(&device.label)),
                    );
                    devices.append(QVariant::from(&entry));
                }
                scan.as_mut().set_devices(devices);
                scan.as_mut().set_searching(false);
                // keep the scanner in use while it is still there; else take the first
                let current = scan.device.to_string();
                if !found.iter().any(|device| device.id == current) {
                    scan.choose_device(
                        found
                            .first()
                            .map(|device| QString::from(&device.id))
                            .unwrap_or_default(),
                    );
                }
            });
        });
    }

    fn choose_device(mut self: Pin<&mut Self>, device: QString) {
        if device == self.device {
            return;
        }
        self.as_mut().rust_mut().device = device.clone();
        self.as_mut().device_changed();
        self.as_mut().learn(Capabilities::default());
        if device.is_empty() {
            return;
        }
        let window = self.qt_thread();
        let asked = device.to_string();
        std::thread::spawn(move || {
            let help = scanimage::ask(
                scanimage::PROGRAM,
                &["-d".into(), asked.clone(), "--help".into()],
            );
            _ = window.queue(move |scan| {
                if scan.device.to_string() == asked {
                    scan.learn(scanimage::parse_capabilities(&help));
                }
            });
        });
    }

    fn learn(mut self: Pin<&mut Self>, capabilities: Capabilities) {
        let can_gray = capabilities.can_gray();
        self.as_mut().rust_mut().capabilities = capabilities;
        self.set_can_gray(can_gray);
    }

    fn preview(self: Pin<&mut Self>) {
        self.take_picture(true);
    }

    fn scan(self: Pin<&mut Self>) {
        self.take_picture(false);
    }

    fn take_picture(mut self: Pin<&mut Self>, for_preview: bool) {
        if self.busy {
            return;
        }
        if self.device.is_empty() {
            self.say(
                &i18nc("@info", "No scanner found. Turn it on, then look again."),
                true,
            );
            return;
        }
        self.as_mut().dismiss_message();
        let wanted = if for_preview {
            PREVIEW_DPI
        } else {
            self.resolution
        };
        let dpi = self.capabilities.resolution(wanted);
        let arguments = scanimage::scan_arguments(
            &self.device.to_string(),
            dpi,
            self.capabilities.mode(self.color),
        );
        let Ok((child, stop)) = scanimage::start(scanimage::PROGRAM, &arguments) else {
            self.say(&scanimage::friendly_error(scanimage::MISSING), true);
            return;
        };
        self.as_mut().rust_mut().running = Some(stop);
        self.as_mut().rust_mut().stopped = false;
        let task = if for_preview {
            i18nc("@info", "Previewing…")
        } else {
            i18nc("@info", "Scanning…")
        };
        self.as_mut().set_task(translate(&task));
        self.as_mut().set_busy(true);

        let window = self.qt_thread();
        std::thread::spawn(move || {
            let output = child.wait_with_output();
            // read and packed here: a large page takes a moment
            let page = output
                .as_ref()
                .ok()
                .filter(|output| output.status.success())
                .and_then(|output| {
                    Page::from_png(&output.stdout)?
                        .with_dpi(dpi.unwrap_or(wanted))
                        .to_png()
                });
            _ = window.queue(move |mut scan| {
                scan.as_mut().rust_mut().running = None;
                scan.as_mut().set_busy(false);
                let output = match output {
                    Ok(output) => scanimage::picture(output, scan.stopped),
                    Err(error) => Err((scanimage::friendly_error(&error.to_string()), true)),
                };
                match (output, page) {
                    (Err((text, is_error)), _) => scan.say(&text, is_error),
                    (Ok(_), None) => {
                        scan.say(
                            &i18nc("@info", "The scanner sent nothing readable. Try again."),
                            true,
                        );
                    }
                    (Ok(_), Some(page)) if for_preview => scan.show_preview(&page),
                    (Ok(_), Some(page)) => scan.add_page(&page),
                }
            });
        });
    }

    fn show_preview(mut self: Pin<&mut Self>, png: &[u8]) {
        match self.as_mut().rust_mut().write_preview(png) {
            Ok(file) => self.set_shown(url_of(&file)),
            Err(_) => self.say(
                &i18nc("@info", "The page could not be kept. Is the disk full?"),
                true,
            ),
        }
    }

    fn add_page(mut self: Pin<&mut Self>, png: &[u8]) {
        if self.as_mut().rust_mut().document.add(png).is_err() {
            self.say(
                &i18nc("@info", "The page could not be kept. Is the disk full?"),
                true,
            );
            return;
        }
        self.as_mut().pages_changed_in_document();
        let last = self.document.pages().len() - 1;
        self.show_page(last as i32);
    }

    fn pages_changed_in_document(self: Pin<&mut Self>) {
        let pages = self
            .document
            .pages()
            .iter()
            .map(|page| QString::from(&*page.to_string_lossy()))
            .collect();
        self.set_pages(pages);
    }

    fn cancel(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().stopped = true;
        if let Some(running) = &self.running {
            running.stop();
        }
    }

    fn show_page(self: Pin<&mut Self>, index: i32) {
        let page = usize::try_from(index)
            .ok()
            .and_then(|index| self.document.pages().get(index))
            .map(|page| url_of(page));
        if let Some(page) = page {
            self.set_shown(page);
        }
    }

    fn remove_page(mut self: Pin<&mut Self>, index: i32) {
        if let Ok(index) = usize::try_from(index) {
            self.as_mut().rust_mut().document.remove(index);
            self.forget_page();
        }
    }

    fn clear_pages(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().document.clear();
        self.forget_page();
    }

    /// With the last page gone the area shows nothing; a preview stays.
    fn forget_page(mut self: Pin<&mut Self>) {
        self.as_mut().pages_changed_in_document();
        if self.document.pages().is_empty()
            && self.shown.file_name().to_string().starts_with("page-")
        {
            self.set_shown(QUrl::default());
        }
    }

    fn save_to(self: Pin<&mut Self>, file: &QUrl) {
        let Some(path) = file.to_local_file().filter(|path| !path.is_empty()) else {
            self.say(&i18nc("@info", "Pick a folder on this computer."), true);
            return;
        };
        let mut path = path.to_string();
        // the file name's ending says the format, whatever the list said
        let ending = Path::new(&path)
            .extension()
            .and_then(|ending| ending.to_str())
            .and_then(format_of);
        let format = ending.map_or_else(|| self.format.to_string(), Into::into);
        if ending.is_none() {
            path = format!("{path}.{format}");
        }
        match self.document.save(Path::new(&path), &format) {
            Ok(first) => {
                let name = first
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                self.say(
                    &i18nc("@info %1 is a file name", "Saved as %1.").with(name),
                    false,
                );
            }
            Err(text) => self.say(&text, true),
        }
    }
}

impl ScanControllerRust {
    fn write_preview(&mut self, png: &[u8]) -> std::io::Result<PathBuf> {
        if self.previews.is_none() {
            self.previews = Some(tempfile::Builder::new().prefix("choutes-scan-").tempdir()?);
        }
        // a new name each time, or the window would show the old picture
        self.preview_serial += 1;
        let folder = self.previews.as_ref().expect("made above").path();
        let file = folder.join(format!("preview-{}.png", self.preview_serial));
        std::fs::write(&file, png)?;
        _ = std::fs::remove_file(folder.join(format!("preview-{}.png", self.preview_serial - 1)));
        Ok(file)
    }
}
