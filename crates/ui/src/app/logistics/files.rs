//! Adding a stock sheet (P9.10): the files chosen are read on the device, added in one go once
//! they are checked, and their photos sent after, one by one. A file is taken back whole.

use super::super::Nav;
use super::Page;
use super::changes::Changes;
use crate::screens::logistics_check::{Check, NotASheet, Photo};
use crate::screens::logistics_file::{FileForm, NotAdded, Photos, Read, Refused, Step, Tab};
use crate::screens::logistics_notice::Notice;
use crate::screens::logistics_photo as photo;
use crate::screens::logistics_words::new_id;
use crate::shared::drive::send_percent;
use crate::shared::load::Load;
use crate::shared::sheet::{self, Packed, Table};
use leptos::prelude::*;
use std::future::Future;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::stock_files::{Added, StockFile};
use wasm_bindgen::JsValue;

#[derive(Clone, Copy)]
pub struct Files {
    pub form: FileForm,
    /// Opens "Add from a file"; what was being checked is still there.
    pub open: Callback<()>,
    pub choose: Callback<Vec<web_sys::File>>,
    pub add: Callback<()>,
    pub undo: Callback<()>,
    pub cancel: Callback<()>,
    pub send_photos: Callback<()>,
    /// Reads the page of a file that was added.
    pub load: Callback<String>,
    turn: StoredValue<u32>,
    queue: StoredValue<Vec<Waits>, LocalStorage>,
}

/// A photo on its way: for which item, and what it is.
#[derive(Clone)]
struct Waits {
    item: String,
    name: String,
    from: From,
}

#[derive(Clone)]
enum From {
    File(web_sys::File),
    Link(String),
}

impl Files {
    /// Another account is here.
    pub fn forget(&self) {
        self.turn.update_value(|n| *n += 1);
        self.queue.set_value(Vec::new());
        self.form.clear();
        self.form.added.set(None);
        self.form.photos.set(None);
        self.form.undoing.set(false);
        self.form.stuck.set(None);
    }
}

pub fn start<F: Future<Output = ()> + 'static>(
    nav: Nav,
    changes: Changes,
    read: impl Fn() -> F + Copy + Send + Sync + 'static,
    page: RwSignal<Page>,
    go: Callback<Page>,
) -> Files {
    let Nav { account, ui, .. } = nav;
    let form = FileForm::new();
    // Another file, or another account: what still runs for the last one stops.
    let turn = StoredValue::new(0u32);
    let queue = StoredValue::new_local(Vec::<Waits>::new());
    // The same for every try of one file: asked twice, it is added once.
    let id = StoredValue::new(String::new());

    let clear = move || {
        turn.update_value(|n| *n += 1);
        form.clear();
    };
    let choose = Callback::new(move |files: Vec<web_sys::File>| {
        if files.is_empty() {
            return;
        }
        clear();
        let mine = turn.get_value();
        id.set_value(new_id());
        let first = files[0].name();
        form.name.set(first);
        form.step.set(Step::Reading(None));
        leptos::task::spawn_local(async move {
            let arabic = ui.lang.get_untracked() == Lang::Ar;
            let found = find_sheet(files, arabic).await;
            if turn.get_value() != mine {
                return;
            }
            let refuse = |why| {
                form.refused.set(Some(why));
                form.step.set(Step::Choose);
            };
            let Some(Found {
                name,
                table,
                loose,
                packed,
            }) = found
            else {
                return refuse(Refused::NotRead);
            };
            form.name.set(name);
            let rows = table.len().saturating_sub(1) as u32;
            form.step.set(Step::Reading(Some((
                rows,
                (loose.len() + packed.len()) as u32,
            ))));
            form.read.set(Read {
                table,
                photos: vec![],
            });
            let fits = changes.shown.with_untracked(|s| untrack(|| form.check(s)));
            if let Err(why) = fits {
                return refuse(match why {
                    NotASheet::NoName => Refused::NoName,
                    NotASheet::TooMany => Refused::TooMany,
                });
            }
            let mut photos = loose;
            for p in packed {
                // One that can't be unpacked is as if it wasn't there.
                if let Some(f) = p.open().await.and_then(|b| file(&b, &p.name)) {
                    photos.push(f);
                }
                if turn.get_value() != mine {
                    return;
                }
            }
            form.urls.set(photos.iter().map(to_look_at).collect());
            form.read
                .update(|r| r.photos = photos.iter().map(web_sys::File::name).collect());
            form.files.set_value(photos);
            let has = changes
                .shown
                .with_untracked(|s| untrack(|| form.check(s)))
                .unwrap_or_default();
            form.tab.set(if !has.new.is_empty() {
                Tab::New
            } else if !has.to.is_empty() {
                Tab::To
            } else {
                Tab::Out
            });
            form.step.set(Step::Check);
        });
    });

    let send_photos = Callback::new(move |_: ()| {
        let all = queue.get_value();
        if all.is_empty()
            || form
                .photos
                .with_untracked(|p| p.as_ref().is_some_and(|p| p.going))
        {
            return;
        }
        let of = form
            .added
            .with_untracked(|a| a.as_ref().map(|a| a.0.clone()));
        form.photos.update(|p| {
            let p = p.get_or_insert_default();
            p.total = p.total.max(all.len() as u32);
            p.failed.clear();
            p.going = true;
        });
        // Another file added meanwhile has its own.
        let still = move || {
            form.added
                .with_untracked(|a| a.as_ref().map(|a| a.0.clone()))
                == of
        };
        leptos::task::spawn_local(async move {
            let mut left = Vec::new();
            for w in all {
                let got = async {
                    let (supa, s) = account.server()?;
                    match &w.from {
                        From::Link(url) => supa.item_photo_from_link(&s, &w.item, url).await,
                        From::File(f) => {
                            let code = |c: &str| ErrorCode::parse(c).unwrap_or(ErrorCode::F500);
                            if let Some(c) = photo::check(&f.name(), f.size()) {
                                return Err(code(c));
                            }
                            let small = crate::screens::upload_media::small_jpeg(f).await;
                            let url = supa
                                .item_photo_link(&s, Some(&w.item), &f.name(), f.size() as u64)
                                .await?;
                            let sent = send_percent(&url, f, |_| ()).await.map_err(code)?;
                            supa.finish_item_photo(&s, &sent, small.as_deref(), None)
                                .await
                        }
                    }
                }
                .await;
                if !still() {
                    return;
                }
                form.photos.update(|p| {
                    let p = p.get_or_insert_default();
                    match got {
                        Ok(()) => p.sent += 1,
                        Err(c) => {
                            p.failed.push(w.name.clone());
                            p.code = c.as_str().into();
                        }
                    }
                });
                if got.is_err() {
                    left.push(w);
                }
            }
            queue.set_value(left);
            form.photos.update(|p| {
                if let Some(p) = p {
                    p.going = false;
                }
            });
            read().await;
        });
    });

    let add = Callback::new(move |_: ()| {
        if form.step.get_untracked() != Step::Check {
            return;
        }
        let mine = turn.get_value();
        form.not_added.set(None);
        form.step.set(Step::Adding);
        leptos::task::spawn_local(async move {
            changes.send_all().await;
            let check: Check = changes
                .shown
                .with_untracked(|s| untrack(|| form.check(s)))
                .unwrap_or_default();
            let rows: Vec<_> = check.send.iter().map(|r| r.0.clone()).collect();
            let (file, name) = (id.get_value(), form.name.get_untracked());
            let left_out = check.out.len() as u32;
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.add_stock_file(&s, &file, &name, &rows, &check.categories, left_out)
                        .await
                }
                Err(code) => Err(code),
            };
            if turn.get_value() != mine {
                return;
            }
            let items = match got {
                Ok(Added::Items(items)) => items,
                Ok(Added::Changed) => {
                    read().await;
                    form.not_added.set(Some(NotAdded::Changed));
                    form.step.set(Step::Check);
                    return;
                }
                Err(code) => {
                    form.not_added
                        .set(Some(NotAdded::Error(code.as_str().into())));
                    form.step.set(Step::Check);
                    return;
                }
            };
            let files = form.files.get_value();
            let photos: Vec<Waits> = check
                .send
                .iter()
                .zip(items)
                .filter_map(|((row, photo), item)| {
                    Some(Waits {
                        item,
                        name: row.name.clone(),
                        from: match photo.as_ref()? {
                            Photo::File(i) => From::File(files.get(*i)?.clone()),
                            Photo::Link(url) => From::Link(url.clone()),
                        },
                    })
                })
                .collect();
            let made = rows.iter().filter(|r| r.item.is_none()).count() as u32;
            form.page.set(Load::Ready(StockFile {
                id: file.clone(),
                name,
                categories: check.categories.iter().map(|c| c.name.clone()).collect(),
                left_out,
                made,
                added_to: rows.len() as u32 - made,
                undone: false,
            }));
            form.added.set(Some((file.clone(), check.rows(), check)));
            form.photos.set((!photos.is_empty()).then(|| Photos {
                total: photos.len() as u32,
                ..Default::default()
            }));
            queue.set_value(photos);
            form.clear();
            // Still on it, or looking at something else meanwhile.
            if page.with_untracked(|p| *p == Page::File(None)) {
                go.run(Page::File(Some(file)));
            }
            read().await;
            send_photos.run(());
        });
    });

    let load = Callback::new(move |file: String| {
        // The one just added is known; it stays while it is read.
        let known = |p: &Load<StockFile>| matches!(p, Load::Ready(f) if f.id == file);
        if !form.page.with_untracked(known) {
            form.page.set(Load::Loading);
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.stock_file(&s, &file).await,
                Err(code) => Err(code),
            };
            if page.with_untracked(|p| *p != Page::File(Some(file.clone()))) {
                return;
            }
            let known = |p: &Load<StockFile>| matches!(p, Load::Ready(f) if f.id == file);
            if got.is_ok() || !form.page.with_untracked(known) {
                form.page.set(got.into());
            }
        });
    });
    let undo = Callback::new(move |_: ()| {
        let Load::Ready(f) = form.page.get_untracked() else {
            return;
        };
        if form.undo_busy.get_untracked() {
            return;
        }
        form.undo_busy.set(true);
        leptos::task::spawn_local(async move {
            changes.send_all().await;
            let got = match account.server() {
                Ok((supa, s)) => supa.undo_stock_file(&s, &f.id).await,
                Err(code) => Err(code),
            };
            form.undo_busy.set(false);
            form.undoing.set(false);
            match got {
                Ok(None) => {
                    form.added.set(None);
                    form.photos.set(None);
                    queue.set_value(Vec::new());
                    form.page.set(Load::Loading);
                    read().await;
                    go.run(Page::Inventory);
                    changes
                        .said
                        .set(Some((Notice::FileUndone { name: f.name }, None)));
                }
                Ok(Some(missing)) => form.stuck.set(Some(missing)),
                Err(code) => {
                    let code = code.as_str().to_string();
                    changes.said.set(Some((Notice::NotUndone { code }, None)));
                }
            }
        });
    });

    Files {
        form,
        open: Callback::new(move |_| go.run(Page::File(None))),
        choose,
        add,
        undo,
        cancel: Callback::new(move |_| {
            clear();
            go.run(Page::Inventory);
        }),
        send_photos,
        load,
        turn,
        queue,
    }
}

struct Found {
    /// The sheet's name, or its .zip's.
    name: String,
    table: Table,
    loose: Vec<web_sys::File>,
    packed: Vec<Packed>,
}

fn is_photo(name: &str) -> bool {
    photo::check(name, 1.0).is_none()
}

/// The first sheet among what was chosen, a .zip opened, and every photo with it.
async fn find_sheet(files: Vec<web_sys::File>, arabic: bool) -> Option<Found> {
    let (loose, rest): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| is_photo(&f.name()));
    let mut packed = Vec::new();
    let mut table = None;
    for f in rest {
        let Some(inside) = zipped(&f).await else {
            if table.is_none() && is_text_name(&f.name()) {
                table = as_text(&f, arabic).await.map(|t| (f.name(), t));
            }
            continue;
        };
        if sheet::is_workbook(&inside) {
            if table.is_none() {
                table = sheet::workbook(&inside).await.map(|t| (f.name(), t));
            }
            continue;
        }
        for p in inside {
            if is_photo(&p.name) {
                packed.push(p);
            } else if table.is_none()
                && let Some(b) = p.open().await
            {
                table = match zipped(&b).await {
                    Some(inside) => sheet::workbook(&inside).await,
                    None if is_text_name(&p.name) => as_text(&b, arabic).await,
                    None => None,
                }
                .map(|t| (f.name(), t));
            }
        }
    }
    let (name, table) = table?;
    Some(Found {
        name,
        table,
        loose,
        packed,
    })
}

fn is_text_name(name: &str) -> bool {
    let name = name.to_lowercase();
    [".csv", ".tsv", ".txt"].iter().any(|e| name.ends_with(e))
}

/// What is inside a .zip or an Excel workbook; None for anything else.
async fn zipped(f: &web_sys::Blob) -> Option<Vec<Packed>> {
    let head = sheet::bytes(&f.slice_with_f64_and_f64(0.0, 4.0).ok()?).await?;
    if !head.starts_with(b"PK") {
        return None;
    }
    // Damaged, it holds nothing to read.
    Some(sheet::unzip(f).await.unwrap_or_default())
}

async fn as_text(f: &web_sys::Blob, arabic: bool) -> Option<Table> {
    // A sheet of 5000 rows is far under it.
    const LONG: f64 = 20_000_000.0;
    if f.size() > LONG {
        return None;
    }
    let text = sheet::text(&sheet::bytes(f).await?, arabic)?;
    Some(sheet::csv(&text)).filter(|t| !t.is_empty())
}

/// A photo out of a .zip, with its name and its type.
fn file(of: &web_sys::Blob, name: &str) -> Option<web_sys::File> {
    let kind = match name.rsplit_once('.')?.1.to_lowercase().as_str() {
        "png" => "image/png",
        "heic" | "heif" => "image/heic",
        _ => "image/jpeg",
    };
    let options = web_sys::FilePropertyBag::new();
    options.set_type(kind);
    let parts = js_sys::Array::of1(of.as_ref() as &JsValue);
    web_sys::File::new_with_blob_sequence_and_options(&parts, name, &options).ok()
}

/// Its address on the device; nothing for a HEIC, which most browsers can't draw.
fn to_look_at(f: &web_sys::File) -> String {
    let name = f.name().to_lowercase();
    if name.ends_with(".heic") || name.ends_with(".heif") {
        return String::new();
    }
    web_sys::Url::create_object_url_with_blob(f).unwrap_or_default()
}
