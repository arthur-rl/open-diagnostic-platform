// use gpui_kit::*;

// use crate::app::OpenDiagnosticPlatform;
// use crate::app::start_voltage_worker;
// use crate::j2534::connection_status::ConnectionStatus;
// use crate::j2534::device::J2534Device;
// use crate::ui::components::button::odp_button;
// use crate::ui::views::device_management::DeviceManagement;

// use crate::obd::types::ObdPid;

// use std::sync::mpsc;
// use std::thread;
// use std::time::Duration;

// pub struct Sidebar {
//     app_state: Entity<OpenDiagnosticPlatform>,
// }

// impl Sidebar {
//     pub fn new(app_state: Entity<OpenDiagnosticPlatform>) -> Self {
//         Self { app_state }
//     }
// }

// fn assert_send<T: Send>() {}

// impl Render for Sidebar {
//     fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//         div()
//             .flex()
//             .flex_col()
//             .h_full()
//             .bg(rgb(0x17191F))
//             .p_3()
//             .gap_3()
//             // Header
//             .child(
//                 div()
//                     .text_color(rgb(0xD5D9E0))
//                     .text_lg()
//                     .child("OPEN DIAGNOSTIC PLATFORM"),
//             )
//             .child(
//                 div()
//                     .flex()
//                     .flex_row()
//                     .items_center()
//                     .gap_3()
//                     .p_3()
//                     .rounded_md()
//                     .bg(rgb(0x29394C))
//                     .text_color(rgb(0xA9C9F2))
//                     .child("◉")
//                     .child("Generic OBD"),
//             )
//             .child(
//                 odp_button("connect-interface", "Connect J2534 Interface").on_click(cx.listener(
//                     |this, _event, _window, cx| {
//                         this.app_state
//                             .update(cx, |app, cx| match J2534Device::open() {
//                                 Ok(mut device) => match device.open_can_channel(500000) {
//                                     Ok(channel_id) => match device.start_obd_filter() {
//                                         Ok(()) => {
//                                             println!("OBD filter started!");
//                                             let (sender, receiver) = mpsc::channel();
//                                             app.voltage_receiver = Some(receiver);
//                                             start_voltage_worker(device, sender);
//                                             cx.spawn(async move |this, cx| {
//                                                 loop {
//                                                     cx.background_executor()
//                                                         .timer(Duration::from_millis(100))
//                                                         .await;

//                                                     if this
//                                                         .update(cx, |app, cx| {
//                                                             app.update_voltage(cx);
//                                                         })
//                                                         .is_err()
//                                                     {
//                                                         break;
//                                                     }
//                                                 }
//                                             })
//                                             .detach();
//                                             app.connection_status = ConnectionStatus::Connected;
//                                             // app.j2534_device = Some(device);
//                                             cx.notify();
//                                         }
//                                         Err(error) => {
//                                             eprintln!("Channel error: {}", error);
//                                             app.connection_status =
//                                                 ConnectionStatus::ConnectionFailed(
//                                                     "Connection failed".to_string(),
//                                                 );
//                                             cx.notify();
//                                         }
//                                     },
//                                     Err(error) => {
//                                         eprintln!("Channel error: {}", error);
//                                         app.connection_status = ConnectionStatus::ConnectionFailed(
//                                             "Connection failed".to_string(),
//                                         );
//                                         cx.notify();
//                                     }
//                                 },
//                                 Err(error) => {
//                                     eprintln!("Filter error: {}", error);
//                                     app.connection_status = ConnectionStatus::ConnectionFailed(
//                                         "Connection failed".to_string(),
//                                     );
//                                     cx.notify();
//                                 }
//                             });
//                     },
//                 )),
//             )
//             .child(
//                 div()
//                     .text_xs()
//                     .text_color(rgb(0x8993A3))
//                     .child("MANUFACTURERS"),
//             )
//             .children(
//                 [
//                     "Volkswagen Group",
//                     "BMW",
//                     "Ford",
//                     "Stellantis",
//                     "Mercedes-Benz",
//                     "Toyota",
//                 ]
//                 .iter()
//                 .map(|manufacturer| {
//                     div()
//                         .flex()
//                         .flex_row()
//                         .items_center()
//                         .gap_3()
//                         .p_3()
//                         .rounded_md()
//                         .text_color(rgb(0xD5D9E0))
//                         .cursor_pointer()
//                         .child("🚗")
//                         .child(*manufacturer)
//                 }),
//             )
//             .child(div().flex_1()) // Pushes everything below it to the bottom
//             .child(
//                 div()
//                     .flex()
//                     .flex_col()
//                     .gap_3()
//                     .child(odp_button("settings", "Settings"))
//                     .child(
//                         odp_button("manage-devices", "Manage Devices").on_click(cx.listener(
//                             |this, _event, _window, cx| {
//                                 let app_state = this.app_state.clone();
//                                 println!("on click manage devices");
//                                 let bounds = Bounds::centered(None, size(px(900.0), px(600.0)), cx);

//                                 cx.open_window(
//                                     WindowOptions {
//                                         window_bounds: Some(WindowBounds::Windowed(bounds)),
//                                         ..Default::default()
//                                     },
//                                     move |_, cx| cx.new(|_| DeviceManagement::new(app_state)),
//                                 )
//                                 .detach_and_log_err(cx);
//                             },
//                         )),
//                     ),
//             )
//     }
// }
