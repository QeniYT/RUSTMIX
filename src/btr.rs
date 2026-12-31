use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver as ChannelReceiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;
use windows::core::HSTRING;
use windows::Devices::Enumeration::DeviceInformation;
use windows::Media::Audio::{AudioPlaybackConnection, AudioPlaybackConnectionOpenResultStatus};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Snapshot {
    devices: Vec<Device>,
    message: String,
}

enum Command {
    Refresh,
    Toggle(String),
}

pub struct Receiver {
    commands: Sender<Command>,
    updates: ChannelReceiver<Snapshot>,
    snapshot: Snapshot,
}

impl Receiver {
    pub fn new() -> Self {
        let (command_tx, command_rx) = mpsc::channel();
        let (update_tx, update_rx) = mpsc::channel();
        thread::spawn(move || worker(command_rx, update_tx));
        Self {
            commands: command_tx,
            updates: update_rx,
            snapshot: Snapshot {
                devices: Vec::new(),
                message: "Pair a phone or tablet in Windows Bluetooth settings, then scan.".into(),
            },
        }
    }

    pub fn refresh(&self) {
        let _ = self.commands.send(Command::Refresh);
    }

    pub fn toggle(&self, index: usize) {
        if let Some(device) = self.snapshot.devices.get(index) {
            let _ = self.commands.send(Command::Toggle(device.id.clone()));
        }
    }

    pub fn devices(&self) -> &[Device] {
        &self.snapshot.devices
    }

    pub fn message(&self) -> &str {
        &self.snapshot.message
    }

    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        loop {
            match self.updates.try_recv() {
                Ok(snapshot) => {
                    changed |= snapshot != self.snapshot;
                    self.snapshot = snapshot;
                }
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return changed,
            }
        }
    }
}

fn worker(commands: ChannelReceiver<Command>, updates: Sender<Snapshot>) {
    let _apartment = crate::wasapi::ComApartment::enter();
    let mut connections: HashMap<String, AudioPlaybackConnection> = HashMap::new();
    let mut state = Snapshot::default();
    let mut refresh = true;
    loop {
        match commands.recv_timeout(Duration::from_secs(2)) {
            Ok(Command::Refresh) => refresh = true,
            Ok(Command::Toggle(id)) => {
                if connections.contains_key(&id) {
                    if let Some(connection) = connections.remove(&id) {
                        let _ = connection.Close();
                    }
                    state.message = "Bluetooth device disconnected.".into();
                } else if connections.len() >= 2 {
                    state.message = "Up to two Bluetooth audio devices can be connected.".into();
                } else {
                    match open_connection(&id) {
                        Ok(connection) => {
                            connections.insert(id, connection);
                            state.message = "Bluetooth audio connected.".into();
                        }
                        Err(error) => {
                            state.message = format!("Bluetooth connection failed: {error}")
                        }
                    }
                }
                refresh = true;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let closed: Vec<_> = connections
                    .iter()
                    .filter_map(|(id, connection)| {
                        connection
                            .State()
                            .ok()
                            .filter(|state| {
                                *state
                                    == windows::Media::Audio::AudioPlaybackConnectionState::Closed
                            })
                            .map(|_| id.clone())
                    })
                    .collect();
                if !closed.is_empty() {
                    for id in closed {
                        if let Some(connection) = connections.remove(&id) {
                            let _ = connection.Close();
                        }
                    }
                    state.message = "A Bluetooth device disconnected.".into();
                    refresh = true;
                }
            }
        }

        if refresh {
            match enumerate(&connections) {
                Ok(devices) => {
                    state.devices = devices;
                    if state.devices.is_empty() {
                        state.message =
                            "Pair a phone or tablet in Windows Bluetooth settings, then scan."
                                .into();
                    }
                }
                Err(error) => {
                    state.message = format!("Bluetooth devices unavailable: {error}");
                }
            }
            refresh = false;
        }
        if updates.send(state.clone()).is_err() {
            break;
        }
    }
    for (_, connection) in connections {
        let _ = connection.Close();
    }
}

fn enumerate(
    connections: &HashMap<String, AudioPlaybackConnection>,
) -> windows::core::Result<Vec<Device>> {
    let selector = AudioPlaybackConnection::GetDeviceSelector()?;
    let found = DeviceInformation::FindAllAsyncAqsFilter(&selector)?.get()?;
    let mut devices = Vec::new();
    for index in 0..found.Size()? {
        let information = found.GetAt(index)?;
        let id = information.Id()?.to_string();
        let name = information.Name()?.to_string();
        devices.push(Device {
            connected: connections.contains_key(&id),
            id,
            name,
        });
    }
    for (id, _) in connections {
        if !devices.iter().any(|device| device.id == *id) {
            devices.push(Device {
                id: id.clone(),
                name: id.clone(),
                connected: true,
            });
        }
    }
    devices.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(devices)
}

fn open_connection(id: &str) -> windows::core::Result<AudioPlaybackConnection> {
    let connection = AudioPlaybackConnection::TryCreateFromId(&HSTRING::from(id))?;
    connection.StartAsync()?.get()?;
    let result = connection.OpenAsync()?.get()?;
    if result.Status()? != AudioPlaybackConnectionOpenResultStatus::Success {
        let code = result.ExtendedError()?;
        return Err(windows::core::Error::from(code));
    }
    Ok(connection)
}
