use crate::audio::{FrameQueue, Options};
use std::ptr::null_mut;
use std::sync::{Condvar, Mutex};
use windows::{
    core::{implement, Interface, BSTR, HRESULT, PWSTR},
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName, Media::Audio::*, System::Com::*,
        System::Variant::VT_BLOB,
    },
};
use windows_core::AsImpl;

pub struct ComApartment(bool);
impl ComApartment {
    pub fn enter() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() })
    }
}
impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn endpoints(input: bool) -> windows::core::Result<Vec<(String, String)>> {
    unsafe {
        let e = enumerator()?;
        let list =
            e.EnumAudioEndpoints(if input { eCapture } else { eRender }, DEVICE_STATE_ACTIVE)?;
        let mut out = Vec::new();
        for i in 0..list.GetCount()? {
            let d = list.Item(i)?;
            let ptr = d.GetId()?;
            let id = ptr.to_string().unwrap_or_default();
            CoTaskMemFree(Some(ptr.0.cast()));
            let name = d
                .OpenPropertyStore(STGM_READ)
                .and_then(|s| s.GetValue(&PKEY_Device_FriendlyName))
                .map(|v| {
                    BSTR::try_from(&v)
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                })
                .unwrap_or_default();
            out.push((id.clone(), if name.is_empty() { id } else { name }));
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(out)
    }
}
pub fn devices(input: bool) -> Vec<(i32, String)> {
    let _com = ComApartment::enter();
    let mut list = vec![(-1, "Windows default".into())];
    if let Ok(entries) = endpoints(input) {
        list.extend(
            entries
                .into_iter()
                .enumerate()
                .map(|(i, (_, name))| (i as i32, name)),
        );
    }
    list
}

// Read the meters of active playback sessions on every active output device.
pub fn playback_sessions() -> Vec<(u32, f32)> {
    use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
    let _com = ComApartment::enter();
    let mut result = Vec::new();
    unsafe {
        let Ok(devices) =
            enumerator().and_then(|e| e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE))
        else {
            return result;
        };
        for i in 0..devices.GetCount().unwrap_or(0) {
            let Ok(device) = devices.Item(i) else {
                continue;
            };
            let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                continue;
            };
            let Ok(sessions) = manager.GetSessionEnumerator() else {
                continue;
            };
            for j in 0..sessions.GetCount().unwrap_or(0) {
                let Ok(session) = sessions.GetSession(j) else {
                    continue;
                };
                if session.GetState().ok() != Some(AudioSessionStateActive) {
                    continue;
                }
                let Ok(control) = session.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                if control.IsSystemSoundsSession().0 == 0 {
                    continue;
                }
                let Ok(pid) = control.GetProcessId() else {
                    continue;
                };
                if pid <= 4 || pid == std::process::id() {
                    continue;
                }
                let Ok(meter) = session.cast::<IAudioMeterInformation>() else {
                    continue;
                };
                if let Ok(peak) = meter.GetPeakValue() {
                    result.push((pid, peak));
                }
            }
        }
    }
    result
}
fn endpoint(input: bool, id: i32) -> windows::core::Result<IMMDevice> {
    unsafe {
        let e = enumerator()?;
        if id == -1 {
            return e.GetDefaultAudioEndpoint(if input { eCapture } else { eRender }, eConsole);
        }
        let entries = endpoints(input)?;
        let name = entries
            .get(id as usize)
            .map(|x| &x.0)
            .ok_or_else(windows::core::Error::from_win32)?;
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        e.GetDevice(PWSTR(wide.as_ptr() as *mut u16))
    }
}

// Endpoint loopback includes UI playback if both use the same device.
pub fn same_render_endpoint(a: i32, b: i32) -> bool {
    let _com = ComApartment::enter();
    unsafe {
        let id = |n| -> Option<String> {
            let ptr = endpoint(false, n).ok()?.GetId().ok()?;
            let value = ptr.to_string().ok();
            CoTaskMemFree(Some(ptr.0.cast()));
            value
        };
        match (id(a), id(b)) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
    }
}

#[derive(Clone, Copy)]
struct Layout {
    channels: usize,
    float: bool,
}
impl Layout {
    fn format(self, rate: u32) -> WAVEFORMATEX {
        let bits = if self.float { 32 } else { 16 };
        WAVEFORMATEX {
            wFormatTag: if self.float { 3 } else { 1 },
            nChannels: self.channels as u16,
            nSamplesPerSec: rate,
            nAvgBytesPerSec: rate * self.channels as u32 * bits / 8,
            nBlockAlign: (self.channels as u16 * bits as u16 / 8),
            wBitsPerSample: bits as u16,
            cbSize: 0,
        }
    }
    unsafe fn read(self, ptr: *const u8, frame: usize) -> [f32; 2] {
        let read = |ch: usize| {
            let n = frame * self.channels + ch;
            if self.float {
                (ptr as *const f32).add(n).read_unaligned()
            } else {
                (ptr as *const i16).add(n).read_unaligned() as f32 / 32768.0
            }
        };
        let l = read(0);
        [l, if self.channels == 2 { read(1) } else { l }]
    }
    unsafe fn write(self, ptr: *mut u8, frame: usize, x: [f32; 2]) {
        for ch in 0..self.channels {
            let v = if self.channels == 1 {
                (x[0] + x[1]) * 0.5
            } else {
                x[ch]
            };
            let n = frame * self.channels + ch;
            if self.float {
                (ptr as *mut f32).add(n).write_unaligned(v.clamp(-1., 1.));
            } else {
                (ptr as *mut i16)
                    .add(n)
                    .write_unaligned((v.clamp(-1., 1.) * 32767.) as i16);
            }
        }
    }
}
struct Client {
    client: IAudioClient,
    layout: Layout,
    size: u32,
}
impl Client {
    fn open(input: bool, id: i32, opts: Options) -> Result<Self, String> {
        unsafe {
            let dev = endpoint(input, id).map_err(|e| e.to_string())?;
            let client: IAudioClient = dev.Activate(CLSCTX_ALL, None).map_err(|e| e.to_string())?;
            Self::initialize(client, opts, false, false)
        }
    }
    fn open_loopback(id: i32, opts: Options) -> Result<Self, String> {
        unsafe {
            let dev = endpoint(false, id).map_err(|e| e.to_string())?;
            let client: IAudioClient = dev.Activate(CLSCTX_ALL, None).map_err(|e| e.to_string())?;
            Self::initialize(client, opts, true, false)
        }
    }
    fn initialize(
        client: IAudioClient,
        opts: Options,
        loopback: bool,
        process_loopback: bool,
    ) -> Result<Self, String> {
        unsafe {
            let exclusive = opts.driver == 1 && !loopback;
            let mode = if exclusive {
                AUDCLNT_SHAREMODE_EXCLUSIVE
            } else {
                AUDCLNT_SHAREMODE_SHARED
            };
            let mut last = String::new();
            for channels in [2, 1] {
                for float in [true, false] {
                    let layout = Layout { channels, float };
                    let fmt = layout.format(opts.rate);
                    let client = client.clone();
                    if exclusive && client.IsFormatSupported(mode, &fmt, None).is_err() {
                        continue;
                    }
                    let flags = if exclusive {
                        0
                    } else if process_loopback {
                        // Process-loopback rejects SRC_DEFAULT_QUALITY and NOPERSIST
                        // with AUDCLNT_E_INVALID_STREAM_FLAG (0x88890021).
                        AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    } else {
                        AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                            | 0x08000000
                            | AUDCLNT_STREAMFLAGS_NOPERSIST
                            | if loopback {
                                AUDCLNT_STREAMFLAGS_LOOPBACK
                            } else {
                                0
                            }
                    };
                    // Windows chooses the minimum supported buffer when zero is requested.
                    let duration = opts.buffer_ms as i64 * 10000;
                    match client.Initialize(mode, flags, duration, 0, &fmt, None) {
                        Ok(()) => {
                            let size = client.GetBufferSize().map_err(|e| e.to_string())?;
                            return Ok(Self {
                                client,
                                layout,
                                size,
                            });
                        }
                        Err(e) => last = e.to_string(),
                    }
                }
            }
            Err(format!("WASAPI: {last}"))
        }
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct ProcessActivation {
    result: Mutex<Option<Result<IAudioClient, String>>>,
    ready: Condvar,
}
impl IActivateAudioInterfaceCompletionHandler_Impl for ProcessActivation_Impl {
    fn ActivateCompleted(
        &self,
        operation: Option<&IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        let result = (|| {
            let operation =
                operation.ok_or_else(|| "Audio activation returned no result".to_string())?;
            let mut hr = HRESULT(0);
            let mut object = None;
            unsafe { operation.GetActivateResult(&mut hr, &mut object) }
                .map_err(|e| e.to_string())?;
            hr.ok().map_err(|e| e.to_string())?;
            object
                .ok_or_else(|| "Audio activation returned no client".to_string())?
                .cast::<IAudioClient>()
                .map_err(|e| e.to_string())
        })();
        *self.result.lock().unwrap() = Some(result);
        self.ready.notify_one();
        Ok(())
    }
}

fn process_client(pid: u32) -> Result<IAudioClient, String> {
    let activation = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    let activation_size = std::mem::size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>();
    let activation_data = unsafe { CoTaskMemAlloc(activation_size).cast::<u8>() };
    if activation_data.is_null() {
        return Err("Could not allocate process loopback activation data".into());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(
            &activation as *const AUDIOCLIENT_ACTIVATION_PARAMS as *const u8,
            activation_data,
            activation_size,
        );
    }
    let prop_raw = windows_core::imp::PROPVARIANT {
        Anonymous: windows_core::imp::PROPVARIANT_0 {
            Anonymous: windows_core::imp::PROPVARIANT_0_0 {
                vt: VT_BLOB.0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: windows_core::imp::PROPVARIANT_0_0_0 {
                    blob: windows_core::imp::BLOB {
                        cbSize: activation_size as u32,
                        pBlobData: activation_data,
                    },
                },
            },
        },
    };
    let prop = unsafe { windows::core::PROPVARIANT::from_raw(prop_raw) };
    let callback = ProcessActivation {
        result: Mutex::new(None),
        ready: Condvar::new(),
    };
    let handler: IActivateAudioInterfaceCompletionHandler = callback.into();
    unsafe {
        ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&prop),
            &handler,
        )
        .map_err(|e| e.to_string())?;
    }
    let state = unsafe { handler.as_impl() };
    let mut result = state.result.lock().unwrap();
    while result.is_none() {
        result = state.ready.wait(result).unwrap();
    }
    result.take().unwrap()
}
pub struct Capture {
    client: Client,
    service: IAudioCaptureClient,
    pub queue: FrameQueue,
}
impl Capture {
    pub fn open(id: i32, opts: Options) -> Result<Self, String> {
        Self::from_client(Client::open(true, id, opts)?, opts.rate)
    }
    pub fn open_loopback(id: i32, opts: Options) -> Result<Self, String> {
        Self::from_client(Client::open_loopback(id, opts)?, opts.rate)
    }
    pub fn open_process(pid: u32, opts: Options) -> Result<Self, String> {
        if pid == 0 {
            return Err("Выберите приложение для захвата".into());
        }
        let client = process_client(pid)?;
        Self::from_client(Client::initialize(client, opts, true, true)?, opts.rate)
    }
    fn from_client(client: Client, rate: u32) -> Result<Self, String> {
        unsafe {
            let service = client.client.GetService().map_err(|e| e.to_string())?;
            client.client.Start().map_err(|e| e.to_string())?;
            Ok(Self {
                client,
                service,
                queue: FrameQueue::new(rate),
            })
        }
    }
    pub fn poll(&mut self) -> Result<(), String> {
        unsafe {
            loop {
                if self
                    .service
                    .GetNextPacketSize()
                    .map_err(|e| e.to_string())?
                    == 0
                {
                    break;
                }
                let mut ptr = null_mut();
                let mut frames = 0;
                let mut flags = 0;
                self.service
                    .GetBuffer(&mut ptr, &mut frames, &mut flags, None, None)
                    .map_err(|e| e.to_string())?;
                for n in 0..frames as usize {
                    let x = if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || ptr.is_null() {
                        [0.; 2]
                    } else {
                        self.client.layout.read(ptr, n)
                    };
                    self.queue.push(x);
                }
                self.service
                    .ReleaseBuffer(frames)
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.client.Stop();
        }
    }
}
pub struct Playback {
    client: Client,
    service: IAudioRenderClient,
}
impl Playback {
    pub fn open(id: i32, opts: Options) -> Result<Self, String> {
        unsafe {
            let client = Client::open(false, id, opts)?;
            let service: IAudioRenderClient =
                client.client.GetService().map_err(|e| e.to_string())?;
            let ptr = service.GetBuffer(client.size).map_err(|e| e.to_string())?;
            std::ptr::write_bytes(
                ptr,
                0,
                client.size as usize
                    * client.layout.channels
                    * if client.layout.float { 4 } else { 2 },
            );
            service
                .ReleaseBuffer(client.size, 0)
                .map_err(|e| e.to_string())?;
            client.client.Start().map_err(|e| e.to_string())?;
            Ok(Self { client, service })
        }
    }
    pub fn available(&self) -> Result<usize, String> {
        unsafe {
            let used = self
                .client
                .client
                .GetCurrentPadding()
                .map_err(|e| e.to_string())?;
            Ok(self.client.size.saturating_sub(used) as usize)
        }
    }
    pub fn write(&mut self, frames: &[[f32; 2]]) -> Result<(), String> {
        if frames.is_empty() {
            return Ok(());
        }
        unsafe {
            let ptr = self
                .service
                .GetBuffer(frames.len() as u32)
                .map_err(|e| e.to_string())?;
            for (n, x) in frames.iter().enumerate() {
                self.client.layout.write(ptr, n, *x);
            }
            self.service
                .ReleaseBuffer(frames.len() as u32, 0)
                .map_err(|e| e.to_string())
        }
    }
}
impl Drop for Playback {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.client.Stop();
        }
    }
}
