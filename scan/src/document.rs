// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pages scanned so far, kept as PNG files in a folder of their own
//! until Scan closes, and written out as one PDF or as pictures.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use flate2::{Compression, write::ZlibEncoder};
use image::ExtendedColorType;
use image::codecs::jpeg::{JpegEncoder, PixelDensity};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, TextStr};
use tempfile::TempDir;

use crate::words::{Text, i18nc};

const MM_PER_INCH: f64 = 25.4;
const DEFAULT_DPI: u32 = 150;
const JPEG_QUALITY: u8 = 90;
/// Higher than a JPEG of its own: a PDF is what people keep.
const PDF_JPEG_QUALITY: u8 = 94;

/// A scanned page, 8 bits for each gray or red, green and blue.
pub struct Page {
    width: u32,
    height: u32,
    gray: bool,
    dpi: u32,
    dots: Vec<u8>,
}

impl Page {
    /// None when it isn't a whole PNG picture.
    pub fn from_png(data: &[u8]) -> Option<Self> {
        let mut decoder = png::Decoder::new(io::Cursor::new(data));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().ok()?;
        let mut dots = vec![0; reader.output_buffer_size()?];
        let frame = reader.next_frame(&mut dots).ok()?;
        dots.truncate(frame.buffer_size());
        // a scan has nothing to see through
        let (gray, samples, kept) = match frame.color_type {
            png::ColorType::Grayscale => (true, 1, 1),
            png::ColorType::GrayscaleAlpha => (true, 2, 1),
            png::ColorType::Rgb | png::ColorType::Indexed => (false, 3, 3),
            png::ColorType::Rgba => (false, 4, 3),
        };
        if samples != kept {
            dots = dots
                .chunks_exact(samples)
                .flat_map(|dot| &dot[..kept])
                .copied()
                .collect();
        }
        let dpi = match reader.info().pixel_dims {
            Some(size) if size.unit == png::Unit::Meter && size.xppu > 0 => {
                (f64::from(size.xppu) * MM_PER_INCH / 1000.0).round() as u32
            }
            _ => DEFAULT_DPI,
        };
        Some(Self {
            width: frame.width,
            height: frame.height,
            gray,
            dpi: dpi.max(1),
            dots,
        })
    }

    /// The resolution it was scanned with, which the scanner leaves out.
    pub fn with_dpi(self, dpi: i32) -> Self {
        Self {
            dpi: u32::try_from(dpi)
                .ok()
                .filter(|dpi| *dpi > 0)
                .unwrap_or(DEFAULT_DPI),
            ..self
        }
    }

    pub fn to_png(&self) -> Option<Vec<u8>> {
        let mut data = Vec::new();
        let mut encoder = png::Encoder::new(&mut data, self.width, self.height);
        encoder.set_color(if self.gray {
            png::ColorType::Grayscale
        } else {
            png::ColorType::Rgb
        });
        encoder.set_depth(png::BitDepth::Eight);
        let per_meter = (f64::from(self.dpi) / MM_PER_INCH * 1000.0).round() as u32;
        encoder.set_pixel_dims(Some(png::PixelDimensions {
            xppu: per_meter,
            yppu: per_meter,
            unit: png::Unit::Meter,
        }));
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&self.dots).ok()?;
        writer.finish().ok()?;
        Some(data)
    }

    fn to_jpeg(&self, quality: u8) -> Option<Vec<u8>> {
        let mut data = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut data, quality);
        encoder.set_pixel_density(PixelDensity::dpi(self.dpi.try_into().unwrap_or(u16::MAX)));
        let color = if self.gray {
            ExtendedColorType::L8
        } else {
            ExtendedColorType::Rgb8
        };
        encoder
            .encode(&self.dots, self.width, self.height, color)
            .ok()?;
        Some(data)
    }
}

/// "pdf", "jpg" or "png" for the ending of a file name.
pub fn format_of(ending: &str) -> Option<&'static str> {
    match ending.to_lowercase().as_str() {
        "pdf" => Some("pdf"),
        "jpg" | "jpeg" => Some("jpg"),
        "png" => Some("png"),
        _ => None,
    }
}

#[derive(Default)]
pub struct Document {
    /// made with the first page
    folder: Option<TempDir>,
    pages: Vec<PathBuf>,
    serial: u32,
}

impl Document {
    pub fn pages(&self) -> &[PathBuf] {
        &self.pages
    }

    pub fn add(&mut self, png: &[u8]) -> io::Result<()> {
        if self.folder.is_none() {
            self.folder = Some(tempfile::Builder::new().prefix("choutes-scan-").tempdir()?);
        }
        self.serial += 1;
        let file = self
            .folder
            .as_ref()
            .expect("made above")
            .path()
            .join(format!("page-{}.png", self.serial));
        fs::write(&file, png)?;
        self.pages.push(file);
        Ok(())
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.pages.len() {
            _ = fs::remove_file(self.pages.remove(index));
        }
    }

    pub fn clear(&mut self) {
        for page in self.pages.drain(..) {
            _ = fs::remove_file(page);
        }
    }

    fn read(page: &Path) -> Result<Page, Text> {
        fs::read(page)
            .ok()
            .and_then(|data| Page::from_png(&data))
            .ok_or(i18nc("@info", "A scanned page could not be read back."))
    }

    /// The first file written. Several pages as pictures are numbered files.
    pub fn save(&self, path: &Path, format: &str) -> Result<PathBuf, Text> {
        const NOT_SAVED: Text = i18nc("@info", "The file could not be saved there.");
        if self.pages.is_empty() {
            return Err(i18nc(
                "@info",
                "There is nothing to save yet. Scan a page first.",
            ));
        }
        if format == "pdf" {
            let pages = self
                .pages
                .iter()
                .map(|page| Self::read(page))
                .collect::<Result<Vec<_>, _>>()?;
            let data = pdf(&pages).ok_or(i18nc("@info", "The PDF could not be written."))?;
            write_whole(path, &data).map_err(|_| NOT_SAVED)?;
            return Ok(path.into());
        }
        let mut first = None;
        for (index, page) in self.pages.iter().enumerate() {
            let target = if self.pages.len() == 1 {
                path.into()
            } else {
                numbered(path, index + 1)
            };
            let page = Self::read(page)?;
            let data = if format == "jpg" {
                page.to_jpeg(JPEG_QUALITY)
            } else {
                page.to_png()
            };
            write_whole(&target, &data.ok_or(NOT_SAVED)?).map_err(|_| NOT_SAVED)?;
            first.get_or_insert(target);
        }
        first.ok_or(NOT_SAVED)
    }
}

/// letter.jpg, 2: letter-2.jpg
fn numbered(path: &Path, number: usize) -> PathBuf {
    let part =
        |text: Option<&std::ffi::OsStr>| text.unwrap_or_default().to_string_lossy().into_owned();
    path.with_file_name(format!(
        "{}-{number}.{}",
        part(path.file_stem()),
        part(path.extension())
    ))
}

/// Written beside, then renamed: a full disk leaves no half file behind.
fn write_whole(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    fs::write(&part, data)
        .and_then(|()| fs::rename(&part, path))
        .inspect_err(|_| _ = fs::remove_file(&part))
}

/// One PDF page for each scanned page, in its real size.
fn pdf(pages: &[Page]) -> Option<Vec<u8>> {
    let (catalog, tree, info) = (Ref::new(1), Ref::new(2), Ref::new(3));
    // page, picture and what draws it
    let refs = |index: usize| {
        let first = 4 + 3 * index as i32;
        (Ref::new(first), Ref::new(first + 1), Ref::new(first + 2))
    };
    let mut pdf = Pdf::new();
    pdf.set_version(1, 6);
    pdf.catalog(catalog).pages(tree);
    pdf.document_info(info).creator(TextStr("Choutes Scan"));
    pdf.pages(tree)
        .kids((0..pages.len()).map(|index| refs(index).0))
        .count(pages.len() as i32);
    for (index, scanned) in pages.iter().enumerate() {
        let (page_ref, picture_ref, content_ref) = refs(index);
        let points = |dots: u32| (f64::from(dots) / f64::from(scanned.dpi) * 72.0) as f32;
        let (width, height) = (points(scanned.width), points(scanned.height));

        let mut page = pdf.page(page_ref);
        page.parent(tree)
            .media_box(Rect::new(0.0, 0.0, width, height))
            .contents(content_ref);
        page.resources()
            .x_objects()
            .pair(Name(b"Page"), picture_ref);
        page.finish();

        let mut content = Content::new();
        content.save_state();
        content.transform([width, 0.0, 0.0, height, 0.0, 0.0]);
        content.x_object(Name(b"Page"));
        content.restore_state();
        pdf.stream(content_ref, &content.finish());

        // text on white is smaller without loss, a photo is smaller as JPEG
        let mut exact = ZlibEncoder::new(Vec::new(), Compression::default());
        exact.write_all(&scanned.dots).ok()?;
        let exact = exact.finish().ok()?;
        let jpeg = scanned.to_jpeg(PDF_JPEG_QUALITY)?;
        let (data, filter) = if jpeg.len() < exact.len() {
            (jpeg, Filter::DctDecode)
        } else {
            (exact, Filter::FlateDecode)
        };
        let mut picture = pdf.image_xobject(picture_ref, &data);
        picture.filter(filter);
        picture
            .width(scanned.width as i32)
            .height(scanned.height as i32)
            .bits_per_component(8);
        if scanned.gray {
            picture.color_space().device_gray();
        } else {
            picture.color_space().device_rgb();
        }
    }
    Some(pdf.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 300 × 400 dots at 150 dpi: 2 × 2.67 inches, 144 × 192 points.
    fn page(gray: bool) -> Vec<u8> {
        let dots = vec![200; 300 * 400 * if gray { 1 } else { 3 }];
        Page {
            width: 300,
            height: 400,
            gray,
            dpi: 150,
            dots,
        }
        .to_png()
        .unwrap()
    }

    fn document(pages: usize) -> Document {
        let mut document = Document::default();
        for index in 0..pages {
            document.add(&page(index == 1)).unwrap();
        }
        document
    }

    fn count(data: &[u8], words: &str) -> usize {
        data.windows(words.len())
            .filter(|part| *part == words.as_bytes())
            .count()
    }

    #[test]
    fn a_page_keeps_its_size() {
        let read = Page::from_png(&page(false)).unwrap();
        assert_eq!(
            (read.width, read.height, read.gray, read.dpi),
            (300, 400, false, 150)
        );
        assert_eq!(read.with_dpi(600).dpi, 600);
        assert!(Page::from_png(b"not a picture").is_none());
        let whole = page(false);
        assert!(Page::from_png(&whole[..whole.len() / 2]).is_none());
    }

    #[test]
    fn other_kinds_of_png_are_read() {
        for (color, depth, data, gray) in [
            (
                png::ColorType::Grayscale,
                png::BitDepth::One,
                vec![0b1000_0000],
                true,
            ),
            (
                png::ColorType::GrayscaleAlpha,
                png::BitDepth::Eight,
                vec![255, 9, 0, 9],
                true,
            ),
            (
                png::ColorType::Rgba,
                png::BitDepth::Eight,
                vec![255, 255, 255, 9, 0, 0, 0, 9],
                false,
            ),
            (
                png::ColorType::Rgb,
                png::BitDepth::Sixteen,
                [vec![255; 6], vec![0; 6]].concat(),
                false,
            ),
        ] {
            let mut file = Vec::new();
            let mut encoder = png::Encoder::new(&mut file, 2, 1);
            encoder.set_color(color);
            encoder.set_depth(depth);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&data)
                .unwrap();
            let read = Page::from_png(&file).unwrap();
            let expected = if gray {
                vec![255, 0]
            } else {
                vec![255, 255, 255, 0, 0, 0]
            };
            assert_eq!(
                (read.gray, read.dpi, read.dots),
                (gray, DEFAULT_DPI, expected),
                "{color:?}"
            );
        }
    }

    #[test]
    fn pages_are_added_and_removed() {
        let mut document = document(3);
        let second = document.pages()[1].clone();
        assert!(second.exists());
        document.remove(1);
        document.remove(7);
        assert_eq!(document.pages().len(), 2);
        assert!(!second.exists());
        document.add(&page(false)).unwrap();
        assert!(document.pages()[2].ends_with("page-4.png"));
        document.clear();
        assert!(document.pages().is_empty());
    }

    #[test]
    fn saves_one_pdf() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("letter.pdf");
        assert_eq!(document(3).save(&path, "pdf").unwrap(), path);
        let data = fs::read(&path).unwrap();
        assert!(data.starts_with(b"%PDF-1.6"));
        assert_eq!(count(&data, "/Type /Page\n"), 3);
        assert_eq!(count(&data, "/MediaBox [0 0 144 192]"), 3);
        assert_eq!(count(&data, "/DeviceGray"), 1);
        assert_eq!(
            fs::read_dir(&folder).unwrap().count(),
            1,
            "nothing is left beside it"
        );
    }

    #[test]
    fn saves_pictures() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("letter.v2.jpg");
        assert_eq!(document(1).save(&path, "jpg").unwrap(), path);
        assert!(fs::read(&path).unwrap().starts_with(&[0xff, 0xd8]));
        assert_eq!(
            document(2).save(&path, "jpg").unwrap(),
            folder.path().join("letter.v2-1.jpg")
        );
        assert!(folder.path().join("letter.v2-2.jpg").exists());
        let png = folder.path().join("letter.png");
        document(1).save(&png, "png").unwrap();
        assert_eq!(Page::from_png(&fs::read(&png).unwrap()).unwrap().dpi, 150);
    }

    #[test]
    fn says_why_it_could_not_save() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("letter.pdf");
        assert!(
            document(0)
                .save(&path, "pdf")
                .unwrap_err()
                .text
                .contains("nothing to save")
        );
        let nowhere = folder.path().join("missing/letter.pdf");
        assert!(
            document(1)
                .save(&nowhere, "pdf")
                .unwrap_err()
                .text
                .contains("could not be saved")
        );
        let broken = document(1);
        fs::write(&broken.pages()[0], b"gone").unwrap();
        assert!(
            broken
                .save(&path, "pdf")
                .unwrap_err()
                .text
                .contains("read back")
        );
        assert!(!path.exists());
        assert_eq!(
            (format_of("JPEG"), format_of("pdf"), format_of("txt")),
            (Some("jpg"), Some("pdf"), None)
        );
    }
}
