//! *Atlantis Evolution*'s 2004 program (the retail CD of The Adventure
//! Company), which is *Atlantis III*'s engine grown (atlantis4-re decisions
//! 0007 and 0008): which build a folder holds, and where each of its data
//! files is.
//!
//! The CD's installer copies the four discs to the hard disk, one folder per
//! disc (`cd0` .. `cd4`, each with its `datas\`), and writes the install type
//! `FLA` in the registry (`HKLM\SOFTWARE\Atlantis Interactive\Atlantis
//! Evolution`, `Install`). With that type the program builds every data path
//! from the folder the file belongs to: the disc-0 folders under `cd0\`, the
//! per-disc ones under the current disc's `cd<N>\`, which `Menu_TestChangeCD`
//! sets (atlantis4-re `subsystems/cd2004-files.md`). Addresses are
//! atlantis4-cd-en-3022848's.
//!
//! The Italian *Atlantis Collection* DVD (2014) installs the same program,
//! rebuilt on 2004-10-07 (atlantis4-collection-it-3022848: the CD's code
//! but for its version line, a key test in the logos and one more
//! language in the font's character sets; atlantis4-re
//! `binaries/README.md`), with Italian `loc\` data and the same `FLA`
//! layout, but its installer leaves out disc 2's places, films and music
//! ([`missing_disc2`]).
//!
//! The Czech *Atlantis Evolution CZ* of the magazine *Level* 153's DVD
//! (CINEMAX, 2007) installs that rebuilt program too, byte for byte, with
//! the CD's English voices and films, Czech texts (`loc\text\tch\`,
//! Windows-1250) and disc 2 complete; its installer writes the registry's
//! `Language` = `gbr` and `LanguageST` = `tch` (atlantis4-re
//! `discs/dvd-cs-level153.md`). One program standing for two editions,
//! the edition comes from the install ([`identify_install`]).

use md5::{Digest, Md5};

use crate::exe::pe_timestamp;

/// The file name of the program.
pub const EXE_NAME: &str = "Atlantis Evolution.exe";

/// A known build of the 2004 program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Build {
    /// `atlantis4-<medium>-<language>-<size>`.
    pub id: &'static str,
    /// The edition, for people.
    pub label: &'static str,
    /// The language of its texts (the installer's `LanguageST`: `gbr`,
    /// `ita`, `tch`), as the label names it.
    pub language: &'static str,
    pub size: u64,
    /// The PE header's `TimeDateStamp`.
    pub pe_timestamp: u32,
    /// MD5 of the whole file.
    pub md5: [u8; 16],
    /// Whether the font file's character-set chain has the `tch` case:
    /// `ANSI_CHARSET` with `SousTitre` = `tch` gives `EASTEUROPE_CHARSET`
    /// (0xee) in the 2004-10-07 rebuild (FUN_0041e500), ANSI in the CD's
    /// program (FUN_0041e480; atlantis4-re experiment 2026-11-26-01).
    pub tch_east_europe: bool,
}

/// The builds this port knows: the North American CD's, which the European
/// CD ships too (the same `Data1.cab`), the Italian *Atlantis Collection*
/// DVD's, and the Czech *Level* DVD's, the collection's file under the
/// edition's own id ([`identify_install`]; [`identify`] gives the
/// collection's row, the first with that MD5).
pub const KNOWN_BUILDS: [Build; 4] = [
    Build {
        id: "atlantis4-cd-en-3022848",
        label: "Atlantis Evolution (2004), CD",
        language: "English",
        size: 3_022_848,
        // 2004-09-28 07:51:02 UTC.
        pe_timestamp: 0x4159_17e6,
        md5: [
            0x21, 0x99, 0xbc, 0x93, 0xd2, 0xac, 0x3f, 0x8b, 0x42, 0x79, 0xe0, 0xdb, 0x89, 0x85,
            0x59, 0xe8,
        ],
        tch_east_europe: false,
    },
    // The Italian *Atlantis Collection* DVD's (Inno Setup installer of
    // 2014, one language; its registry `Language` is `ita`): the CD's
    // program rebuilt nine days later, the same size.
    Build {
        id: COLLECTION_BUILD,
        label: "Atlantis Evolution (2004), Atlantis Collection",
        language: "Italian",
        size: 3_022_848,
        // 2004-10-07 13:43:47 UTC.
        pe_timestamp: 0x4165_4813,
        md5: [
            0x13, 0xc5, 0x7a, 0x67, 0x50, 0xa2, 0xe5, 0x6e, 0xf1, 0x87, 0x11, 0x6a, 0x9c, 0x03,
            0x1a, 0xc5,
        ],
        tch_east_europe: true,
    },
    // The Czech *Atlantis Evolution CZ* of the magazine *Level* 153's DVD
    // (Inno Setup installer of CINEMAX, 2007; registry `Language` = `gbr`,
    // `LanguageST` = `tch`): the collection's program, byte for byte.
    Build {
        id: DVD_CS_BUILD,
        label: "Atlantis Evolution (2004), Level DVD (CINEMAX)",
        language: "Czech",
        size: 3_022_848,
        pe_timestamp: 0x4165_4813,
        md5: [
            0x13, 0xc5, 0x7a, 0x67, 0x50, 0xa2, 0xe5, 0x6e, 0xf1, 0x87, 0x11, 0x6a, 0x9c, 0x03,
            0x1a, 0xc5,
        ],
        tch_east_europe: true,
    },
    // The French *Hits Collection* CDs (Redump 22045..22048): the
    // collection's program, byte for byte, as a player's install reports
    // it (size and MD5, issue #9; its discs not seen), with French data
    // (`loc\voix\fra`, `loc\text\fra`).
    Build {
        id: HITS_FR_BUILD,
        label: "Atlantis Evolution (2004), Hits Collection",
        language: "French",
        size: 3_022_848,
        pe_timestamp: 0x4165_4813,
        md5: [
            0x13, 0xc5, 0x7a, 0x67, 0x50, 0xa2, 0xe5, 0x6e, 0xf1, 0x87, 0x11, 0x6a, 0x9c, 0x03,
            0x1a, 0xc5,
        ],
        tch_east_europe: true,
    },
];

/// The Italian *Atlantis Collection*'s program's id in [`KNOWN_BUILDS`].
pub const COLLECTION_BUILD: &str = "atlantis4-collection-it-3022848";

/// The Czech *Level* 153 DVD's edition's id in [`KNOWN_BUILDS`]: an alias
/// of [`COLLECTION_BUILD`] (the same file).
pub const DVD_CS_BUILD: &str = "atlantis4-dvd-cs-3022848";

/// The French *Hits Collection*'s edition's id in [`KNOWN_BUILDS`]: an
/// alias of [`COLLECTION_BUILD`] (the same file).
pub const HITS_FR_BUILD: &str = "atlantis4-hits-fr-3022848";

/// The folders of disc 2's world data (`cd2\datas\<folder>`) in the CD's
/// installation, 1142 files: the folders the Italian *Atlantis
/// Collection*'s installer does not create (it installs only
/// `cd2\datas\loc\bink\ita`; atlantis4-re `discs/it-collection.md`).
pub const DISC2_FOLDERS: [&str; 8] = [
    "spw", "warp", "binkdial", "bink", "music", "binktraj", "spf", "map",
];

/// The folders of [`DISC2_FOLDERS`] that the install `src` lacks (absent
/// or empty): none for the CD's installation, all eight for the Italian
/// *Atlantis Collection*'s as its installer leaves it. The scripts move to
/// disc 2 at chapter 10 (`changecd=2`, `chapi010.con`), whose places and
/// films are then missing.
pub fn missing_disc2(src: &dyn atlantis_data::FileSource) -> Vec<&'static str> {
    DISC2_FOLDERS
        .iter()
        .copied()
        .filter(|f| src.list(&format!("cd2/datas/{f}")).is_empty())
        .collect()
}

/// Why an install does not open: disc 2's world data are missing
/// ([`missing_disc2`]). Its text tells the player what to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingDisc2 {
    /// The edition ([`edition_label`]).
    pub edition: String,
    /// The folders missing under `cd2\datas\`.
    pub folders: Vec<&'static str>,
    /// Whether the build is the Italian *Atlantis Collection*'s.
    pub collection: bool,
}

impl std::fmt::Display for MissingDisc2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "This installation of {} lacks the places, films and music of the game's \
             second CD (in cd2\\datas\\: {}), where the game goes at chapter 10.",
            self.edition,
            self.folders.join(", ")
        )?;
        if self.collection {
            write!(
                f,
                " The Italian Atlantis Collection DVD's installer does not install them."
            )?;
        }
        write!(
            f,
            "\n\nThe English 2004 CD's installation holds them: copy its cd2 folder into \
             this installation, merging it with the cd2 folder already there (keep \
             cd2\\datas\\loc\\bink\\ita), then open this folder again. On the other three \
             discs the two editions share every file outside the language folders but one \
             subtitle timing file."
        )
    }
}

impl std::error::Error for MissingDisc2 {}

/// [`MissingDisc2`] for the install `src` of `build`, `None` when disc 2's
/// world data are there.
pub fn check_disc2(src: &dyn atlantis_data::FileSource, build: &Build) -> Option<MissingDisc2> {
    let folders = missing_disc2(src);
    (!folders.is_empty()).then(|| MissingDisc2 {
        edition: edition_label(build),
        folders,
        collection: build.id == COLLECTION_BUILD,
    })
}

/// The two sprite libraries shipped beside the program (2002-05-14), the
/// same files as *Atlantis V*'s: name, size, PE timestamp, MD5.
pub const SPR_DLLS: [(&str, u64, u32, [u8; 16]); 2] = [
    (
        "spr_p5.dll",
        155_648,
        0x3ce1_3047,
        [
            0xdf, 0xf1, 0x0a, 0xb7, 0xa8, 0xb3, 0xc8, 0xa3, 0x55, 0x3b, 0x11, 0x65, 0xf5, 0x8b,
            0x76, 0x6e,
        ],
    ),
    (
        "spr_p6.dll",
        155_648,
        0x3ce1_33b7,
        [
            0xd8, 0x89, 0x44, 0x3f, 0xf5, 0xe4, 0x52, 0xe8, 0x13, 0x2e, 0x3f, 0x4b, 0xb2, 0xd6,
            0x13, 0x5c,
        ],
    ),
];

/// Why a file is not a known build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExeError {
    NotPe,
    Unknown {
        size: u64,
        pe_timestamp: u32,
        md5: String,
    },
}

impl std::fmt::Display for ExeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExeError::NotPe => write!(f, "the game's executable is not a Windows executable"),
            ExeError::Unknown {
                size,
                pe_timestamp,
                md5,
            } => write!(
                f,
                "the game's executable is not a known build of Atlantis Evolution (2004) ({size} bytes, PE timestamp {pe_timestamp:#010x}, MD5 {md5})"
            ),
        }
    }
}

impl std::error::Error for ExeError {}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Which known build `exe` is (size, PE timestamp, then MD5).
pub fn identify(exe: &[u8]) -> Result<&'static Build, ExeError> {
    let stamp = pe_timestamp(exe).ok_or(ExeError::NotPe)?;
    let size = exe.len() as u64;
    let md5: [u8; 16] = Md5::digest(exe).into();
    KNOWN_BUILDS
        .iter()
        .find(|b| b.size == size && b.pe_timestamp == stamp && b.md5 == md5)
        .ok_or(ExeError::Unknown {
            size,
            pe_timestamp: stamp,
            md5: hex(&md5),
        })
}

/// The edition of the install `src` whose program is `build`: the
/// collection's program with Czech texts (`cd0\datas\loc\text\tch\`,
/// which the Italian collection does not have) is the Czech *Level* DVD's
/// ([`DVD_CS_BUILD`]), with French texts (`cd0\datas\loc\text\fra\`)
/// the French *Hits Collection*'s ([`HITS_FR_BUILD`]); any other stays
/// `build`.
pub fn edition_of(src: &dyn atlantis_data::FileSource, build: &'static Build) -> &'static Build {
    if build.id != COLLECTION_BUILD {
        return build;
    }
    let edition = if !src.list("cd0/datas/loc/text/tch").is_empty() {
        DVD_CS_BUILD
    } else if !src.list("cd0/datas/loc/text/fra").is_empty() {
        HITS_FR_BUILD
    } else {
        return build;
    };
    KNOWN_BUILDS
        .iter()
        .find(|b| b.id == edition)
        .unwrap_or(build)
}

/// The edition of the install `src`: its program identified
/// ([`identify`]), then told apart by the install ([`edition_of`]);
/// `None` when there is no program.
pub fn identify_install(
    src: &dyn atlantis_data::FileSource,
) -> Option<Result<&'static Build, ExeError>> {
    let exe = src.read(EXE_NAME)?;
    Some(identify(&exe).map(|b| edition_of(src, b)))
}

/// The registry values `Language` and `LanguageST` the installers write
/// (the start-up reads both, FUN_004a1710; `Langue` and `SousTitre` come
/// from them when `Atlantis4.cfg` names none): the folder of
/// `cd0\datas\loc\voix\` and that of `cd0\datas\loc\text\`, the
/// install's only ones (`gbr` / `gbr` for the CD, `ita` / `ita` for the
/// Italian collection, `gbr` / `tch` for the Czech *Level* DVD). A
/// missing folder takes the other's.
pub fn install_languages(src: &dyn atlantis_data::FileSource) -> (Vec<u8>, Vec<u8>) {
    let only = |dir: &str| {
        let folders = src.list(dir);
        if folders.len() > 1 {
            log::warn!("no single install language: {dir} holds {folders:?}");
        }
        folders.first().cloned()
    };
    let voices = only("cd0/datas/loc/voix");
    let texts = only("cd0/datas/loc/text");
    let language = voices.clone().or(texts.clone()).unwrap_or_default();
    let language_st = texts.or(voices).unwrap_or_default();
    (language.into_bytes(), language_st.into_bytes())
}

/// The build of the program in the install `dir` (its `Atlantis
/// Evolution.exe`), as [`identify_install`]; `None` when there is no
/// program.
pub fn identify_dir(dir: &std::path::Path) -> Option<Result<&'static Build, ExeError>> {
    identify_install(&atlantis_data::StdDir::new(dir))
}

/// The edition's name for the game library and the window: the game, the
/// year of its program, the medium and the language (atlantis4-re decision
/// 0008: "Atlantis Evolution (2004), CD, English"; the Italian collection's
/// as *Atlantis III*'s, "Atlantis Evolution (2004), Atlantis Collection,
/// Italian"; the Czech *Level* DVD's "Atlantis Evolution (2004), Level DVD
/// (CINEMAX), Czech").
pub fn edition_label(build: &Build) -> String {
    format!("{}, {}", build.label, build.language)
}

/// Which of the CD's four discs `src` is (the disc's root: a drive, a copy
/// or a CD image), 0 when none. The discs hold the installer's InstallShield
/// cabinets only, which the installer unpacks into `cd0` .. `cd4`: disc 1
/// `Atlantis Evolution.msi` and `Data1.cab`, disc N (2..4) `Data<N>.cab`
/// with the end of the previous one's, `Data<N-1>1.cab` (the CD images of
/// atlantis4-re `discs/`).
pub fn disc_number(src: &dyn atlantis_data::FileSource) -> u8 {
    if src.size("Atlantis Evolution.msi").is_some() && src.size("Data1.cab").is_some() {
        return 1;
    }
    (2..=4u8)
        .find(|n| {
            src.size(&format!("Data{n}.cab")).is_some()
                && src.size(&format!("Data{}1.cab", n - 1)).is_some()
        })
        .unwrap_or(0)
}

/// A data folder, as one of the program's path builders names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    // The disc-0 folders.
    /// `wam\` (FUN_00417340).
    Wam,
    /// `sfx\` (FUN_004177e0).
    Sfx,
    /// `scenar\` (FUN_00419080).
    Scenar,
    /// `spr\` (FUN_00418d50).
    Spr,
    /// `menu\desc\` (FUN_00418a20).
    MenuDesc,
    /// `menu\spr_` (FUN_00419240, FUN_00419510): the name follows directly.
    MenuSpr,
    /// `loc\voix\<language>\` (FUN_00417b10, FUN_00417dc0).
    Voices,
    /// `loc\text\<language>\` (FUN_00419880, FUN_00419b30).
    Texts,
    // The per-disc folders.
    /// `warp\` (FUN_00417670).
    Warp,
    /// `music\` (FUN_004179a0).
    Music,
    /// `spw\` (FUN_00418070).
    Spw,
    /// `bink\` (FUN_004181e0, FUN_004185d0).
    Bink,
    /// `loc\bink\<language>\` (FUN_00418350).
    LocalBink,
    /// `binktraj\` (FUN_00418740).
    BinkTraj,
    /// `binkdial\` (FUN_004188b0).
    BinkDial,
    /// `map\` (FUN_00418be0).
    Map,
    /// `spf\` (FUN_00418f10).
    Spf,
    /// `puzzles\` (FUN_00417500).
    Puzzles,
}

impl Folder {
    /// Whether the folder is on disc 0 (`cd0\`), not the current disc's.
    pub fn on_disc0(self) -> bool {
        matches!(
            self,
            Folder::Wam
                | Folder::Sfx
                | Folder::Scenar
                | Folder::Spr
                | Folder::MenuDesc
                | Folder::MenuSpr
                | Folder::Voices
                | Folder::Texts
        )
    }

    /// The folder's text under `Datas\` (with the language for the `loc`
    /// folders: the registry's code, `gbr` for the English CD).
    fn text(self, language: &str) -> String {
        let fixed = match self {
            Folder::Wam => "wam\\",
            Folder::Sfx => "sfx\\",
            Folder::Scenar => "scenar\\",
            Folder::Spr => "spr\\",
            Folder::MenuDesc => "menu\\desc\\",
            Folder::MenuSpr => "menu\\spr_",
            Folder::Warp => "warp\\",
            Folder::Music => "music\\",
            Folder::Spw => "spw\\",
            Folder::Bink => "bink\\",
            Folder::BinkTraj => "binktraj\\",
            Folder::BinkDial => "binkdial\\",
            Folder::Map => "map\\",
            Folder::Spf => "spf\\",
            Folder::Puzzles => "puzzles\\",
            Folder::Voices => return format!("loc\\voix\\{language}\\"),
            Folder::Texts => return format!("loc\\text\\{language}\\"),
            Folder::LocalBink => return format!("loc\\bink\\{language}\\"),
        };
        fixed.to_string()
    }
}

/// The path of `name` in `folder` for an `FLA` install, the current disc
/// being `disc` (`Menu_TestChangeCD`'s number): `cd0\Datas\...` for a disc-0
/// folder, `cd<disc>\Datas\...` for the others, relative to the program's
/// folder.
pub fn data_path(folder: Folder, name: &str, disc: u32, language: &str) -> String {
    let root = if folder.on_disc0() {
        "cd0\\".to_string()
    } else {
        format!("cd{disc}\\")
    };
    format!("{root}Datas\\{}{name}", folder.text(language))
}

/// The folder a path under `Datas\` belongs to, by its first components
/// (`loc\<voix|text|bink>\<language>\`); `None` for a file of `Datas\`
/// itself or of a folder no path builder names.
pub fn folder_of(rest: &str) -> Option<Folder> {
    let parts: Vec<String> = rest
        .split(['/', '\\'])
        .filter(|p| !p.is_empty())
        .map(|p| p.to_ascii_lowercase())
        .collect();
    let first = parts.first()?;
    if parts.len() < 2 {
        return None;
    }
    Some(match first.as_str() {
        "wam" => Folder::Wam,
        "sfx" => Folder::Sfx,
        "scenar" => Folder::Scenar,
        "spr" => Folder::Spr,
        // `menu\desc\` and `menu\spr_<name>`: both on disc 0.
        "menu" => Folder::MenuDesc,
        "warp" => Folder::Warp,
        "music" => Folder::Music,
        "spw" => Folder::Spw,
        "bink" => Folder::Bink,
        "binktraj" => Folder::BinkTraj,
        "binkdial" => Folder::BinkDial,
        "map" => Folder::Map,
        "spf" => Folder::Spf,
        "puzzles" => Folder::Puzzles,
        "loc" => match parts.get(1).map(String::as_str) {
            Some("voix") => Folder::Voices,
            Some("text") => Folder::Texts,
            Some("bink") => Folder::LocalBink,
            _ => return None,
        },
        _ => return None,
    })
}

/// The install of the 2004 program seen as one game folder: a name under
/// `Datas\` goes to `cd0\Datas\` or to the current disc's `cd<N>\Datas\`
/// by its folder ([`folder_of`], [`Folder::on_disc0`]), a file of `Datas\`
/// itself to the install's `datas\` (`Atlantis4.cfg`), any other name is
/// unchanged. The current disc is `Menu_TestChangeCD`'s number: 1 at
/// start-up for an `FLA` install (@ 0x004a1c24), then `CHANGECD=<n>` of the
/// scripts (@ 0x0045091a) or a loaded game (@ 0x00461b06).
pub struct Evolution2004Source {
    src: std::sync::Arc<dyn atlantis_data::FileSource>,
    disc: std::sync::atomic::AtomicU32,
    build: std::sync::OnceLock<Option<&'static Build>>,
}

impl Evolution2004Source {
    pub fn new(src: std::sync::Arc<dyn atlantis_data::FileSource>) -> Evolution2004Source {
        Evolution2004Source {
            src,
            disc: std::sync::atomic::AtomicU32::new(1),
            build: std::sync::OnceLock::new(),
        }
    }

    /// The install's edition ([`identify_install`], read once); `None`
    /// when its program is missing or not a known build.
    pub fn build(&self) -> Option<&'static Build> {
        *self
            .build
            .get_or_init(|| identify_install(&*self.src).and_then(Result::ok))
    }

    /// The registry's `Language` and `LanguageST` for this install
    /// ([`install_languages`]).
    pub fn install_languages(&self) -> (Vec<u8>, Vec<u8>) {
        install_languages(&*self.src)
    }

    /// The current disc.
    pub fn disc(&self) -> u32 {
        self.disc.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// `Menu_TestChangeCD(n)` for an `FLA` install: the per-disc folders are
    /// read from `cd<n>\` from now on.
    pub fn set_disc(&self, n: u32) {
        self.disc.store(n, std::sync::atomic::Ordering::Relaxed);
    }

    /// Where `name` is in the install.
    pub fn map(&self, name: &str) -> String {
        let n = name.replace('\\', "/");
        let Some(rest) = n
            .get(..6)
            .filter(|d| d.eq_ignore_ascii_case("datas/"))
            .map(|_| &n[6..])
        else {
            return n;
        };
        match folder_of(rest) {
            Some(f) if f.on_disc0() => format!("cd0/datas/{rest}"),
            Some(_) => format!("cd{}/datas/{rest}", self.disc()),
            None => format!("datas/{rest}"),
        }
    }
}

impl atlantis_data::FileSource for Evolution2004Source {
    fn size(&self, name: &str) -> Option<u64> {
        self.src.size(&self.map(name))
    }
    fn read_at(&self, name: &str, offset: u64, len: usize) -> Option<Vec<u8>> {
        self.src.read_at(&self.map(name), offset, len)
    }
    fn has_dir(&self, name: &str) -> bool {
        self.src.has_dir(&self.map(name))
    }
    fn read_beside(&self, name: &str) -> Option<Vec<u8>> {
        self.src.read_beside(name)
    }
    fn list(&self, dir: &str) -> Vec<String> {
        self.src.list(&self.map(dir))
    }
}

/// Whether `dir` looks like the 2004 program's install: the program and
/// `cd0\datas\scenar`.
pub fn holds_evolution_2004(dir: &std::path::Path) -> bool {
    use atlantis_data::FileSource;
    let src = atlantis_data::StdDir::new(dir);
    src.size(EXE_NAME).is_some() && src.has_dir("cd0/datas/scenar")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_builds() {
        assert_eq!(
            hex(&KNOWN_BUILDS[0].md5),
            "2199bc93d2ac3f8b4279e0db898559e8"
        );
        assert_eq!(hex(&SPR_DLLS[0].3), "dff10ab7a8b3c8a3553b1165f58b766e");
        assert_eq!(hex(&SPR_DLLS[1].3), "d889443ff5e452e8132e3f4bb2d6135c");
        assert_eq!(identify(b"MZ"), Err(ExeError::NotPe));
        let it = &KNOWN_BUILDS[1];
        assert_eq!(it.id, COLLECTION_BUILD);
        assert_eq!(hex(&it.md5), "13c57a6750a2e56ef187116a9c031ac5");
        assert_eq!((it.size, it.pe_timestamp), (3_022_848, 0x4165_4813));
        assert_eq!(
            edition_label(it),
            "Atlantis Evolution (2004), Atlantis Collection, Italian"
        );
    }

    /// One program, two editions: the Italian collection's file with Czech
    /// texts is the Czech *Level* DVD's; the registry's two languages from
    /// the voices' and the texts' folders.
    #[test]
    fn the_czech_dvd_by_its_install() {
        use atlantis_data::files::MemFiles;
        let it = &KNOWN_BUILDS[1];
        let cs = &KNOWN_BUILDS[2];
        assert_eq!(
            (it.md5, it.size, it.pe_timestamp),
            (cs.md5, cs.size, cs.pe_timestamp)
        );
        assert_eq!(cs.id, DVD_CS_BUILD);
        assert!(!KNOWN_BUILDS[0].tch_east_europe && it.tch_east_europe && cs.tch_east_europe);
        assert_eq!(
            edition_label(cs),
            "Atlantis Evolution (2004), Level DVD (CINEMAX), Czech"
        );
        let mut m = MemFiles::new();
        m.insert("cd0/datas/loc/text/ita/dial.txt", vec![0]);
        m.insert("cd0/datas/loc/voix/ita/a.ogg", vec![0]);
        assert_eq!(edition_of(&m, it).id, COLLECTION_BUILD);
        assert_eq!(install_languages(&m), (b"ita".to_vec(), b"ita".to_vec()));
        let mut m = MemFiles::new();
        m.insert("cd0/datas/loc/text/tch/dial.txt", vec![0]);
        m.insert("cd0/datas/loc/voix/gbr/a.ogg", vec![0]);
        assert_eq!(edition_of(&m, it).id, DVD_CS_BUILD);
        // The CD's program stays the CD's whatever its texts.
        assert_eq!(edition_of(&m, &KNOWN_BUILDS[0]).id, KNOWN_BUILDS[0].id);
        assert_eq!(install_languages(&m), (b"gbr".to_vec(), b"tch".to_vec()));
        // French texts and voices: the French *Hits Collection* (issue #9:
        // it was labelled the Italian collection).
        let fr = &KNOWN_BUILDS[3];
        assert_eq!(
            (fr.md5, fr.size, fr.pe_timestamp),
            (it.md5, it.size, it.pe_timestamp)
        );
        let mut m = MemFiles::new();
        m.insert("cd0/datas/loc/text/fra/dial.txt", vec![0]);
        m.insert("cd0/datas/loc/voix/fra/a.ogg", vec![0]);
        assert_eq!(edition_of(&m, it).id, HITS_FR_BUILD);
        assert_eq!(
            edition_label(edition_of(&m, it)),
            "Atlantis Evolution (2004), Hits Collection, French"
        );
        assert_eq!(install_languages(&m), (b"fra".to_vec(), b"fra".to_vec()));
        // No voices: the texts' language for both.
        let mut m = MemFiles::new();
        m.insert("cd0/datas/loc/text/gbr/dial.txt", vec![0]);
        assert_eq!(install_languages(&m), (b"gbr".to_vec(), b"gbr".to_vec()));
        assert_eq!(identify_install(&m), None);
    }

    /// Disc 2's world data: all there, all missing (the collection's
    /// install), or some.
    #[test]
    fn disc2_world_data() {
        use atlantis_data::files::MemFiles;
        let mut m = MemFiles::new();
        m.insert("cd2/datas/loc/bink/ita/jaws.bik", vec![0]);
        assert_eq!(missing_disc2(&m), DISC2_FOLDERS);
        let e = check_disc2(&m, &KNOWN_BUILDS[1]).unwrap();
        assert!(e.collection);
        let text = e.to_string();
        assert!(text.contains("Atlantis Evolution (2004), Atlantis Collection, Italian"));
        assert!(text.contains("spw, warp, binkdial, bink, music, binktraj, spf, map"));
        assert!(text.contains("Italian Atlantis Collection DVD's installer"));
        for f in DISC2_FOLDERS {
            m.insert(&format!("cd2/datas/{f}/x"), vec![0]);
        }
        assert!(missing_disc2(&m).is_empty());
        assert_eq!(check_disc2(&m, &KNOWN_BUILDS[1]), None);
        let mut m = MemFiles::new();
        m.insert("cd2/datas/warp/x.jp6", vec![0]);
        let e = check_disc2(&m, &KNOWN_BUILDS[0]).unwrap();
        assert!(!e.collection);
        assert!(!e.to_string().contains("Italian Atlantis Collection DVD"));
        assert_eq!(e.folders.len(), 7);
    }

    #[test]
    fn the_discs_and_the_label() {
        use atlantis_data::files::MemFiles;
        let disc = |names: &[&str]| {
            let mut m = MemFiles::new();
            for n in names {
                m.insert(n, vec![0]);
            }
            disc_number(&m)
        };
        assert_eq!(
            disc(&["Atlantis Evolution.msi", "Data1.cab", "setup.exe"]),
            1
        );
        assert_eq!(disc(&["DATA11.CAB", "DATA2.CAB"]), 2);
        assert_eq!(disc(&["Data21.cab", "Data3.cab"]), 3);
        assert_eq!(disc(&["Data31.cab", "Data4.cab"]), 4);
        assert_eq!(disc(&["Data2.cab"]), 0);
        assert_eq!(disc(&["Data1.cab"]), 0);
        assert_eq!(
            edition_label(&KNOWN_BUILDS[0]),
            "Atlantis Evolution (2004), CD, English"
        );
    }

    #[test]
    fn paths_by_folder_and_disc() {
        assert_eq!(
            data_path(Folder::Scenar, "chapi038.con", 3, "gbr"),
            "cd0\\Datas\\scenar\\chapi038.con"
        );
        assert_eq!(
            data_path(Folder::Warp, "c20004.jp6", 1, "gbr"),
            "cd1\\Datas\\warp\\c20004.jp6"
        );
        assert_eq!(
            data_path(Folder::LocalBink, "x.bik", 2, "gbr"),
            "cd2\\Datas\\loc\\bink\\gbr\\x.bik"
        );
        assert_eq!(
            data_path(Folder::Voices, "a.ogg", 4, "gbr"),
            "cd0\\Datas\\loc\\voix\\gbr\\a.ogg"
        );
        assert_eq!(
            data_path(Folder::MenuSpr, "x.spr", 1, "gbr"),
            "cd0\\Datas\\menu\\spr_x.spr"
        );
    }

    #[test]
    fn names_map_to_the_discs() {
        let m = atlantis_data::files::MemFiles::default();
        let src = Evolution2004Source::new(std::sync::Arc::new(m));
        assert_eq!(
            src.map("Datas/scenar/chapi038.con"),
            "cd0/datas/scenar/chapi038.con"
        );
        assert_eq!(
            src.map("Datas\\warp\\c20004.jp6"),
            "cd1/datas/warp/c20004.jp6"
        );
        src.set_disc(3);
        assert_eq!(
            src.map("datas/loc/bink/gbr/x.bik"),
            "cd3/datas/loc/bink/gbr/x.bik"
        );
        assert_eq!(
            src.map("datas/loc/voix/gbr/a.ogg"),
            "cd0/datas/loc/voix/gbr/a.ogg"
        );
        assert_eq!(src.map("Datas/Atlantis4.cfg"), "datas/Atlantis4.cfg");
        assert_eq!(src.map("Atlantis Evolution.exe"), "Atlantis Evolution.exe");
    }

    /// The CD's install (`ATLANTIS4_CD`): the build is known, and every data
    /// file sits where the rule puts it, the disc-0 folders under `cd0` only
    /// and the others under `cd1`..`cd4` only.
    #[test]
    fn the_cd_install_follows_the_rule() {
        let Some(dir) = std::env::var_os("ATLANTIS4_CD").map(std::path::PathBuf::from) else {
            crate::testing::missing("ATLANTIS4_CD not set");
            return;
        };
        assert!(holds_evolution_2004(&dir));
        let exe = std::fs::read(dir.join(EXE_NAME)).unwrap();
        assert_eq!(identify(&exe).unwrap().id, "atlantis4-cd-en-3022848");
        assert!(missing_disc2(&atlantis_data::StdDir::new(&dir)).is_empty());
        for (name, size, stamp, md5) in SPR_DLLS {
            let d = std::fs::read(dir.join(name)).unwrap();
            let m: [u8; 16] = Md5::digest(&d).into();
            assert_eq!(
                (d.len() as u64, pe_timestamp(&d), m),
                (size, Some(stamp), md5),
                "{name}"
            );
        }
        let folders = [
            (Folder::Wam, "wam"),
            (Folder::Sfx, "sfx"),
            (Folder::Scenar, "scenar"),
            (Folder::Spr, "spr"),
            (Folder::Warp, "warp"),
            (Folder::Music, "music"),
            (Folder::Spw, "spw"),
            (Folder::Bink, "bink"),
            (Folder::BinkTraj, "binktraj"),
            (Folder::BinkDial, "binkdial"),
            (Folder::Map, "map"),
            (Folder::Spf, "spf"),
            (Folder::Puzzles, "puzzles"),
        ];
        for disc in 0..=4u32 {
            let datas = dir.join(format!("cd{disc}")).join("datas");
            for e in std::fs::read_dir(&datas).unwrap().flatten() {
                let n = e.file_name().to_string_lossy().to_ascii_lowercase();
                if n == "menu" || n == "loc" {
                    continue;
                }
                let (f, _) = folders
                    .iter()
                    .find(|(_, t)| *t == n)
                    .unwrap_or_else(|| panic!("cd{disc}: {n}"));
                assert_eq!(f.on_disc0(), disc == 0, "cd{disc}: {n}");
            }
        }
        // Every data file of the install, read through the source by its
        // `Datas\` name with its disc current.
        let src = Evolution2004Source::new(std::sync::Arc::new(atlantis_data::StdDir::new(&dir)));
        let mut n = 0;
        for disc in 0..=4u32 {
            let datas = dir.join(format!("cd{disc}")).join("datas");
            let mut stack = vec![datas.clone()];
            while let Some(d) = stack.pop() {
                for e in std::fs::read_dir(&d).unwrap().flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                        continue;
                    }
                    let rel = p
                        .strip_prefix(&datas)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    if disc > 0 {
                        src.set_disc(disc);
                    }
                    let name = format!("Datas/{rel}");
                    assert_eq!(
                        atlantis_data::FileSource::size(&src, &name),
                        Some(e.metadata().unwrap().len()),
                        "{name} (disc {disc})"
                    );
                    n += 1;
                }
            }
        }
        assert_eq!(n, 7629 - 10, "data files");
        // `loc`: text and voices on disc 0, the localised videos elsewhere.
        assert!(dir.join("cd0/datas/loc/text/gbr").is_dir());
        assert!(dir.join("cd0/datas/loc/voix/gbr").is_dir());
        assert!(dir.join("cd1/datas/loc/bink/gbr").is_dir());
    }
}
