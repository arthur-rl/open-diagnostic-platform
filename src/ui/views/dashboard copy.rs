use gpui::{
    App, AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    QuitMode, Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds,
    WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

use crate::app::OpenDiagnosticPlatform;
use crate::j2534::connection_status::ConnectionStatus;
use crate::j2534::device::J2534Device;
use crate::j2534::manager::J2534Manager;
use crate::obd::types::ObdPid;

pub struct Dashboard {
    app_state: Entity<OpenDiagnosticPlatform>,
}

impl Dashboard {
    pub fn new(app_state: Entity<OpenDiagnosticPlatform>) -> Self {
        Self { app_state }
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1e1e2e))
            .size_full()
            .justify_center()
            .items_center()
            .child(
                div()
                    .text_3xl()
                    .text_color(rgb(0xcdd6f4))
                    .child("Open Diagnostic Platform"),
            )
            .child(self.app_state.read(cx).connection_status.display_text())
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_col()
                    .child(
                        div()
                            .id("decrement")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                if this.j2534_device.is_some() {
                                    println!("Already connected!");
                                    return;
                                }

                                println!("Connecting to J2534...");

                                let mut manager = J2534Manager::new();

                                match manager.discover_drivers() {
                                    Ok(()) => {
                                        println!("J2534 discovery completed!");

                                        for driver in manager.get_drivers() {
                                            println!("Name: {}", driver.name);
                                            println!("Vendor: {}", driver.vendor);
                                            println!("DLL: {}", driver.dll_path);
                                        }
                                    }
                                    Err(error) => {
                                        println!("J2534 discovery failed: {}", error);
                                    }
                                }

                                match J2534Device::open() {
                                    Ok(mut device) => match device.open_can_channel(500000) {
                                        Ok(channel_id) => {
                                            println!("CAN channel opened: {}", channel_id);

                                            match device.start_obd_filter() {
                                                Ok(()) => {
                                                    println!("OBD filter started!");

                                                    this.j2534_device = Some(device);
                                                    this.connection_status =
                                                        ConnectionStatus::Connected;
                                                    if let Some(device) = this.j2534_device.as_ref()
                                                    {
                                                        match device
                                                            .request_pid(ObdPid::VehicleSpeed)
                                                        {
                                                            Ok(coolant_temp) => {
                                                                println!(
                                                                    "Speed: {:.0}",
                                                                    coolant_temp
                                                                );
                                                            }
                                                            Err(error) => {
                                                                println!(
                                                                    "Coolant Temp read failed: {}",
                                                                    error
                                                                );
                                                            }
                                                        }
                                                    }
                                                }

                                                Err(error) => {
                                                    eprintln!("Filter error: {}", error);
                                                    ConnectionStatus::ConnectionFailed(
                                                        "Filter failed".to_string(),
                                                    );
                                                }
                                            }
                                        }

                                        Err(error) => {
                                            eprintln!("Channel error: {}", error);
                                            this.connection_status =
                                                ConnectionStatus::ConnectionFailed(
                                                    "Connection failed".to_string(),
                                                );
                                        }
                                    },

                                    Err(error) => {
                                        eprintln!("J2534 error: {}", error);
                                        this.connection_status = ConnectionStatus::ConnectionFailed(
                                            "Connection failed".to_string(),
                                        );
                                    }
                                }

                                cx.notify();
                            }))
                            .child("Connect J2534 Interface"),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .id("increment")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .child("Settings"),
                    ),
            )
    }
}
