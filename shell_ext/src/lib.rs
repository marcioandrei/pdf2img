use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use windows::core::{implement, Error, Interface, GUID, HRESULT, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, BOOL, CLASS_E_CLASSNOTAVAILABLE, E_INVALIDARG, E_NOINTERFACE, E_POINTER, HMODULE,
    MAX_PATH, S_FALSE, S_OK,
};
use windows::Win32::System::Com::{
    CoTaskMemAlloc, CoTaskMemFree, IBindCtx, IClassFactory, IClassFactory_Impl,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::Win32::System::Threading::{
    CreateProcessW, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, STARTUPINFOW,
};
use windows::Win32::UI::Shell::{
    IEnumExplorerCommand, IEnumExplorerCommand_Impl, IExplorerCommand, IExplorerCommand_Impl,
    IShellItemArray, ECF_DEFAULT, ECF_HASSUBCOMMANDS, ECS_ENABLED, SIGDN_FILESYSPATH,
};

// Matches msix/AppxManifest.xml
const CLSID_PDF2IMG_MENU: GUID = GUID::from_u128(0x7E4C9A1B_3F82_4D56_A912_8C6E4B2F1D07);
const CLSID_VERB_EXPORT: GUID = GUID::from_u128(0x7E4C9A1B_3F82_4D56_A912_8C6E4B2F1D08);
const CLSID_VERB_EXTRACT: GUID = GUID::from_u128(0x7E4C9A1B_3F82_4D56_A912_8C6E4B2F1D09);
const CLSID_VERB_OPEN: GUID = GUID::from_u128(0x7E4C9A1B_3F82_4D56_A912_8C6E4B2F1D0A);

static DLL_HMODULE: AtomicIsize = AtomicIsize::new(0);
static SERVER_LOCKS: AtomicUsize = AtomicUsize::new(0);

fn alloc_co_task_wide(s: &str) -> windows::core::Result<PWSTR> {
    let mut wide: Vec<u16> = s.encode_utf16().collect();
    wide.push(0);
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        let mem = CoTaskMemAlloc(byte_len) as *mut u16;
        if mem.is_null() {
            return Err(Error::from_win32());
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), mem, wide.len());
        Ok(PWSTR(mem))
    }
}

fn exe_path_next_to_dll() -> Option<PathBuf> {
    let raw = DLL_HMODULE.load(Ordering::Relaxed);
    if raw == 0 {
        return None;
    }
    let hmod = HMODULE(raw as *mut c_void);
    let mut buf = vec![0u16; MAX_PATH as usize * 4];
    let len = unsafe { GetModuleFileNameW(hmod, &mut buf) } as usize;
    if len == 0 {
        return None;
    }
    let dll_path = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
    dll_path.parent().map(|dir| dir.join("pdf2img.exe"))
}

fn icon_spec_string() -> Option<String> {
    exe_path_next_to_dll().map(|p| format!("{},0", p.display()))
}

fn collect_selected_paths(items: Option<&IShellItemArray>) -> Vec<String> {
    let mut paths = Vec::new();
    let Some(array) = items else {
        return paths;
    };
    let count = unsafe { array.GetCount().unwrap_or(0) };
    for i in 0..count {
        if let Ok(item) = unsafe { array.GetItemAt(i) } {
            if let Ok(pwstr) = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) } {
                if !pwstr.is_null() {
                    if let Ok(s) = unsafe { pwstr.to_string() } {
                        paths.push(s);
                    }
                    unsafe { CoTaskMemFree(Some(pwstr.0 as *const c_void)) };
                }
            }
        }
    }
    paths
}

fn launch_pdf2img(flag: Option<&str>, paths: &[String]) {
    let Some(exe_path) = exe_path_next_to_dll() else {
        return;
    };
    if paths.is_empty() {
        return;
    }

    let mut cmd_line = format!("\"{}\"", exe_path.display());
    if let Some(f) = flag {
        cmd_line.push(' ');
        cmd_line.push_str(f);
    }
    cmd_line.push_str(" --");
    for p in paths {
        cmd_line.push_str(" \"");
        cmd_line.push_str(p);
        cmd_line.push('"');
    }

    let mut app_wide: Vec<u16> = exe_path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut cmd_wide: Vec<u16> = cmd_line
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let si = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();

    unsafe {
        if CreateProcessW(
            PCWSTR(app_wide.as_mut_ptr()),
            PWSTR(cmd_wide.as_mut_ptr()),
            None,
            None,
            false,
            PROCESS_CREATION_FLAGS(0),
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
        .is_ok()
        {
            let _ = CloseHandle(pi.hProcess);
            let _ = CloseHandle(pi.hThread);
        }
    }
}

#[derive(Clone, Copy)]
enum VerbKind {
    ExportPages,
    ExtractImages,
    OpenViewer,
}

#[implement(IExplorerCommand)]
struct Pdf2ImgSubCommand {
    kind: VerbKind,
}

impl Pdf2ImgSubCommand {
    fn new(kind: VerbKind) -> IExplorerCommand {
        SERVER_LOCKS.fetch_add(1, Ordering::Relaxed);
        Self { kind }.into()
    }
}

impl Drop for Pdf2ImgSubCommand {
    fn drop(&mut self) {
        SERVER_LOCKS.fetch_sub(1, Ordering::Relaxed);
    }
}

impl IExplorerCommand_Impl for Pdf2ImgSubCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Option<&IShellItemArray>) -> windows::core::Result<PWSTR> {
        let title = match self.kind {
            VerbKind::ExportPages => "Exportar páginas para JPG",
            VerbKind::ExtractImages => "Extrair imagens para JPG",
            VerbKind::OpenViewer => "Abrir no visualizador",
        };
        alloc_co_task_wide(title)
    }

    fn GetIcon(&self, _psiitemarray: Option<&IShellItemArray>) -> windows::core::Result<PWSTR> {
        match icon_spec_string() {
            Some(spec) => alloc_co_task_wide(&spec),
            None => Err(Error::from(windows::Win32::Foundation::E_NOTIMPL)),
        }
    }

    fn GetToolTip(&self, _psiitemarray: Option<&IShellItemArray>) -> windows::core::Result<PWSTR> {
        let tip = match self.kind {
            VerbKind::ExportPages => {
                "Converte todas as páginas do PDF em JPG na maior resolução para pasta homônima"
            }
            VerbKind::ExtractImages => {
                "Extrai todas as imagens embutidas do PDF em JPG na resolução nativa máxima"
            }
            VerbKind::OpenViewer => "Abre o PDF no visualizador rápido pdf2img",
        };
        alloc_co_task_wide(tip)
    }

    fn GetCanonicalName(&self) -> windows::core::Result<GUID> {
        Ok(match self.kind {
            VerbKind::ExportPages => CLSID_VERB_EXPORT,
            VerbKind::ExtractImages => CLSID_VERB_EXTRACT,
            VerbKind::OpenViewer => CLSID_VERB_OPEN,
        })
    }

    fn GetState(
        &self,
        _psiitemarray: Option<&IShellItemArray>,
        _foktobeslow: BOOL,
    ) -> windows::core::Result<u32> {
        Ok(ECS_ENABLED.0 as u32)
    }

    fn Invoke(
        &self,
        psiitemarray: Option<&IShellItemArray>,
        _pbc: Option<&IBindCtx>,
    ) -> windows::core::Result<()> {
        let paths = collect_selected_paths(psiitemarray);
        match self.kind {
            VerbKind::ExportPages => launch_pdf2img(Some("--export-pages --format jpg"), &paths),
            VerbKind::ExtractImages => launch_pdf2img(Some("--extract-images --format jpg"), &paths),
            VerbKind::OpenViewer => {
                if let Some(first) = paths.first() {
                    launch_pdf2img(None, std::slice::from_ref(first));
                }
            }
        }
        Ok(())
    }

    fn GetFlags(&self) -> windows::core::Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }

    fn EnumSubCommands(&self) -> windows::core::Result<IEnumExplorerCommand> {
        Err(Error::from(windows::Win32::Foundation::E_NOTIMPL))
    }
}

#[implement(IEnumExplorerCommand)]
struct SubCommandEnum {
    commands: Vec<IExplorerCommand>,
    index: AtomicUsize,
}

impl SubCommandEnum {
    fn new(commands: Vec<IExplorerCommand>, start: usize) -> IEnumExplorerCommand {
        SERVER_LOCKS.fetch_add(1, Ordering::Relaxed);
        Self {
            commands,
            index: AtomicUsize::new(start),
        }
        .into()
    }
}

impl Drop for SubCommandEnum {
    fn drop(&mut self) {
        SERVER_LOCKS.fetch_sub(1, Ordering::Relaxed);
    }
}

impl IEnumExplorerCommand_Impl for SubCommandEnum_Impl {
    fn Next(
        &self,
        celt: u32,
        pelt: *mut Option<IExplorerCommand>,
        pceltfetched: *mut u32,
    ) -> HRESULT {
        if pelt.is_null() {
            return E_POINTER;
        }

        let mut fetched = 0u32;
        while fetched < celt {
            let idx = self.index.load(Ordering::Relaxed);
            if idx >= self.commands.len() {
                break;
            }
            self.index.store(idx + 1, Ordering::Relaxed);
            unsafe {
                ptr::write(pelt.add(fetched as usize), Some(self.commands[idx].clone()));
            }
            fetched += 1;
        }

        if !pceltfetched.is_null() {
            unsafe { *pceltfetched = fetched };
        }

        if fetched == celt {
            S_OK
        } else {
            S_FALSE
        }
    }

    fn Skip(&self, celt: u32) -> windows::core::Result<()> {
        let cur = self.index.load(Ordering::Relaxed);
        let next = cur.saturating_add(celt as usize);
        if next <= self.commands.len() {
            self.index.store(next, Ordering::Relaxed);
            Ok(())
        } else {
            self.index.store(self.commands.len(), Ordering::Relaxed);
            Err(Error::from(S_FALSE))
        }
    }

    fn Reset(&self) -> windows::core::Result<()> {
        self.index.store(0, Ordering::Relaxed);
        Ok(())
    }

    fn Clone(&self) -> windows::core::Result<IEnumExplorerCommand> {
        let idx = self.index.load(Ordering::Relaxed);
        Ok(SubCommandEnum::new(self.commands.clone(), idx))
    }
}

#[implement(IExplorerCommand)]
struct Pdf2ImgRootCommand;

impl Pdf2ImgRootCommand {
    fn new() -> Self {
        SERVER_LOCKS.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for Pdf2ImgRootCommand {
    fn drop(&mut self) {
        SERVER_LOCKS.fetch_sub(1, Ordering::Relaxed);
    }
}

impl IExplorerCommand_Impl for Pdf2ImgRootCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Option<&IShellItemArray>) -> windows::core::Result<PWSTR> {
        alloc_co_task_wide("pdf2img")
    }

    fn GetIcon(&self, _psiitemarray: Option<&IShellItemArray>) -> windows::core::Result<PWSTR> {
        match icon_spec_string() {
            Some(spec) => alloc_co_task_wide(&spec),
            None => Err(Error::from(windows::Win32::Foundation::E_NOTIMPL)),
        }
    }

    fn GetToolTip(&self, _psiitemarray: Option<&IShellItemArray>) -> windows::core::Result<PWSTR> {
        alloc_co_task_wide("pdf2img — Márcio Guimarães")
    }

    fn GetCanonicalName(&self) -> windows::core::Result<GUID> {
        Ok(CLSID_PDF2IMG_MENU)
    }

    fn GetState(
        &self,
        _psiitemarray: Option<&IShellItemArray>,
        _foktobeslow: BOOL,
    ) -> windows::core::Result<u32> {
        Ok(ECS_ENABLED.0 as u32)
    }

    fn Invoke(
        &self,
        _psiitemarray: Option<&IShellItemArray>,
        _pbc: Option<&IBindCtx>,
    ) -> windows::core::Result<()> {
        Ok(())
    }

    fn GetFlags(&self) -> windows::core::Result<u32> {
        Ok(ECF_HASSUBCOMMANDS.0 as u32)
    }

    fn EnumSubCommands(&self) -> windows::core::Result<IEnumExplorerCommand> {
        let cmds = vec![
            Pdf2ImgSubCommand::new(VerbKind::ExportPages),
            Pdf2ImgSubCommand::new(VerbKind::ExtractImages),
            Pdf2ImgSubCommand::new(VerbKind::OpenViewer),
        ];
        Ok(SubCommandEnum::new(cmds, 0))
    }
}

#[implement(IClassFactory)]
struct Pdf2ImgClassFactory;

impl Pdf2ImgClassFactory {
    fn new() -> Self {
        SERVER_LOCKS.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for Pdf2ImgClassFactory {
    fn drop(&mut self) {
        SERVER_LOCKS.fetch_sub(1, Ordering::Relaxed);
    }
}

impl IClassFactory_Impl for Pdf2ImgClassFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Option<&windows::core::IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        if ppvobject.is_null() || riid.is_null() {
            return Err(Error::from(E_POINTER));
        }
        unsafe { *ppvobject = ptr::null_mut() };

        if punkouter.is_some() {
            return Err(Error::from(windows::Win32::Foundation::CLASS_E_NOAGGREGATION));
        }

        let cmd: IExplorerCommand = Pdf2ImgRootCommand::new().into();
        let hr = unsafe { cmd.query(riid, ppvobject) };
        hr.ok()
    }

    fn LockServer(&self, flock: BOOL) -> windows::core::Result<()> {
        if flock.as_bool() {
            SERVER_LOCKS.fetch_add(1, Ordering::Relaxed);
        } else {
            SERVER_LOCKS.fetch_sub(1, Ordering::Relaxed);
        }
        Ok(())
    }
}

#[no_mangle]
pub extern "system" fn DllMain(hinst: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        DLL_HMODULE.store(hinst.0 as isize, Ordering::Relaxed);
    }
    BOOL(1)
}

#[no_mangle]
pub extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if rclsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_INVALIDARG;
    }
    unsafe { *ppv = ptr::null_mut() };

    let clsid = unsafe { *rclsid };
    if clsid != CLSID_PDF2IMG_MENU {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    let factory: IClassFactory = Pdf2ImgClassFactory::new().into();
    let hr = unsafe { factory.query(riid, ppv) };
    if hr.is_ok() {
        S_OK
    } else {
        E_NOINTERFACE
    }
}

#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if SERVER_LOCKS.load(Ordering::Relaxed) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}
