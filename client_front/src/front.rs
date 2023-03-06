extern crate core;

use gtk::{prelude::*, Button, Box, CellRendererText, Label, ListStore, Notebook, Orientation, ScrolledWindow, TreeView, TreeViewColumn, Entry, Adjustment, glib, MessageDialog, MessageType, ButtonsType, Switch};
use crate::server_client::ServerSession;
use crate::menu::{send_connect, send_unsubscribe};
use crate::menu::send_publish;
use crate::menu::send_subscribe;
use crate::menu::send_disconnect;
use structs::connect::Connect;
use gtk::traits::TreeViewColumnExt;

use std::{sync::{Arc, Mutex}};
use std::borrow::Borrow;
use structs::publish::Publish;
use structs::puback::Puback;
use structs::subscribe::{Subscribe, SubscribeTopic};
use structs::unsubscribe::{Unsubscribe, UnsubscribeTopic};
use structs::utils::create_packet_identifier;

pub(crate) fn make_front(server_session: Arc<Mutex<ServerSession>>) {
    // Initialize GTK
    gtk::init().unwrap();

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Cliente MQTT");
    window.set_default_size(500, 500);

    let notebook = Notebook::new();
    window.set_child(Some(&notebook));

    connect_page(server_session.clone(), notebook.clone());

    publish_page(server_session.clone(), notebook.clone());

    subscription_page(server_session.clone(), notebook);

    // Listen for alert messages and display them in the main event loop
    listen_for_alert_messages(server_session.clone(), &window);

    window.show_all();

    window.connect_destroy(move |_| {
        let cloned_session = server_session.clone();
        send_disconnect(cloned_session).expect("Error at disconnect");
        gtk::main_quit();
    });

}


fn listen_for_alert_messages(server_session: Arc<Mutex<ServerSession>>, window: &gtk::Window) {
    let window = window.clone();

    let dialog = Mutex::new(MessageDialog::new(Some(&window), gtk::DialogFlags::MODAL, MessageType::Info, ButtonsType::Ok, "Mensaje publicado"));

    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        let server_session = server_session.as_ref().lock().ok().unwrap();
        if let Ok(_message) = server_session.puback_receiver.try_recv() {
            let dialog_guard = dialog.lock().unwrap();
            dialog_guard.show_all();

            // Connect the "response" signal to a callback function
            dialog_guard.connect_response(|dialog, _| {
                // Hide the dialog when the "OK" button is clicked
                dialog.hide();
            });
        }
        Continue(true)
    });
}

fn connect_page(server_session: Arc<Mutex<ServerSession>>, notebook: Notebook) {
    // Pestaña de conexión
    let connect_page = Box::new(Orientation::Vertical, 0);
    connect_page.set_margin_top(10);
    connect_page.set_margin_bottom(10);
    connect_page.set_margin_start(10);
    connect_page.set_margin_end(10);
    connect_page.set_spacing(10);

    let ip_label = Label::new(Some("IP del servidor:"));
    let ip_entry = Entry::new();
    let port_label = Label::new(Some("Puerto del servidor:"));
    let port_entry = Entry::new();
    let client_id_label = Label::new(Some("clientId:"));
    let client_id_entry = Entry::new();
    let username_label = Label::new(Some("Nombre de usuario:"));
    let username_entry = Entry::new();
    let password_label = Label::new(Some("Contraseña:"));
    let password_entry = Entry::new();
    let last_will_topic_label = Label::new(Some("Last Will Topic:"));
    let last_will_topic_entry = Entry::new();
    let last_will_message_label = Label::new(Some("Last Will Message "));
    let last_will_message_entry = Entry::new();
    let qos_label = Label::new(Some("QoS "));
    let qos = Switch::new();
    let clean_session_label = Label::new(Some("Clean Session "));
    let clean_session = Switch::new();
    let will_retain_label = Label::new(Some("Will Retain "));
    let will_retain = Switch::new();

    let clone = server_session;

    let connect_button = Button::with_label("Conectar");
    connect_button.connect_clicked({
        let _ip_entry = ip_entry.clone();
        let _port_entry = port_entry.clone();
        let client_id_entry = client_id_entry.clone();
        let username_entry = username_entry.clone();
        let password_entry = password_entry.clone();
        let last_will_topic_entry = last_will_topic_entry.clone();
        let last_will_message_entry = last_will_message_entry.clone();
        let clean_session = clean_session.clone();
        let will_retain = will_retain.clone();
        let qos = qos.clone();
        move |_| {
            let connect = Connect {
                protocol: "MQTT".to_string(),
                protocol_level: 4,
                username: Some(username_entry.text().to_string()),
                password: Some(password_entry.text().to_string().into_bytes()),
                clean_session: clean_session.is_active(),
                keep_alive: 0,
                client_id: client_id_entry.text().to_string(),
                will_retain: will_retain.is_active(),
                will_topic: Some(last_will_topic_entry.text().to_string()),
                will_message: Some(last_will_message_entry.text().to_string().into_bytes()),
                qos: if qos.is_active() { 1 } else { 0 },
            };

            let clone_ref = &clone;
            let connect_ref = &connect;

            send_connect(clone_ref.clone(), connect_ref).ok();
        }
    });

    connect_page.pack_start(&ip_label, false, false, 0);
    connect_page.pack_start(&ip_entry, false, false, 0);
    connect_page.pack_start(&port_label, false, false, 0);
    connect_page.pack_start(&port_entry, false, false, 0);
    connect_page.pack_start(&client_id_label, false, false, 0);
    connect_page.pack_start(&client_id_entry, false, false, 0);
    connect_page.pack_start(&username_label, false, false, 0);
    connect_page.pack_start(&username_entry, false, false, 0);
    connect_page.pack_start(&password_label, false, false, 0);
    connect_page.pack_start(&password_entry, false, false, 0);
    connect_page.pack_start(&last_will_topic_label, false, false, 0);
    connect_page.pack_start(&last_will_topic_entry, false, false, 0);
    connect_page.pack_start(&last_will_message_label, false, false, 0);
    connect_page.pack_start(&last_will_message_entry, false, false, 0);

    let vbox_qos = Box::new(gtk::Orientation::Horizontal, 30);
    vbox_qos.add(&qos_label);
    vbox_qos.add(&qos);
    connect_page.pack_start(&vbox_qos, false, false, 0);

    let vbox_clean_session = Box::new(gtk::Orientation::Horizontal, 30);
    vbox_clean_session.add(&clean_session_label);
    vbox_clean_session.add(&clean_session);
    connect_page.pack_start(&vbox_clean_session, false, false, 0);

    let vbox_will_retain = Box::new(gtk::Orientation::Horizontal, 30);
    vbox_will_retain.add(&will_retain_label);
    vbox_will_retain.add(&will_retain);
    connect_page.pack_start(&vbox_will_retain, false, false, 0);

    connect_page.pack_start(&connect_button, false, false, 0);

    notebook.append_page(&connect_page, Some(&Label::new(Some("Conexión"))));
}

fn publish_page(server_session: Arc<Mutex<ServerSession>>, notebook: Notebook) {
    // Pestaña de publicación
    let publish_page = Box::new(Orientation::Vertical, 0);
    publish_page.set_margin_top(10);
    publish_page.set_margin_bottom(10);
    publish_page.set_margin_start(10);
    publish_page.set_margin_end(10);
    publish_page.set_spacing(10);

    let message_label = Label::new(Some("Mensaje:"));
    let message_entry = Entry::new();
    let topic_label = Label::new(Some("Tópico:"));
    let topic_entry = Entry::new();
    let retained_flag_label = Label::new(Some("Mensajes retenidos "));

    let switch = Switch::new();

    let qos_label = Label::new(Some("QoS "));
    let qos = Switch::new();

    let publish_button = Button::with_label("Publicar");
    publish_button.connect_clicked({
        let topic_entry = topic_entry.clone();
        let message_entry = message_entry.clone();
        let switch = switch.clone();
        let qos = qos.clone();
        move |_| {
            // Lógica de publicación
            let (msb, lsb) = create_packet_identifier();
            let publish = Publish{
                dup_flag: false,
                qos: if qos.is_active() { 1 } else { 0 },
                retain_flag: switch.is_active(),
                topic_name: topic_entry.text().to_string(),
                packet_identifier_msb: msb,
                packet_identifier_lsb: lsb,
                payload: message_entry.text().into_bytes()
            };

            let clone_ref = &server_session;
            let publish_ref = &publish;

            send_publish(clone_ref.clone(), publish_ref).ok();
        }
    });

    publish_page.pack_start(&message_label, false, false, 0);
    publish_page.pack_start(&message_entry, false, false, 0);
    publish_page.pack_start(&topic_label, false, false, 0);
    publish_page.pack_start(&topic_entry, false, false, 0);

    // Create a vertical box
    let vbox_inner = Box::new(gtk::Orientation::Horizontal, 30);
    vbox_inner.add(&retained_flag_label);
    vbox_inner.add(&switch);

    publish_page.pack_start(&vbox_inner, false, false, 0);

    let vbox_qos = Box::new(gtk::Orientation::Horizontal, 30);
    vbox_qos.add(&qos_label);
    vbox_qos.add(&qos);
    publish_page.pack_start(&vbox_qos, false, false, 0);

    // publish_page.pack_start(&switch, false, false, 0);
    publish_page.pack_start(&publish_button, false, false, 0);

    notebook.append_page(&publish_page, Some(&Label::new(Some("Publicación"))));

}

fn subscription_page(server_session: Arc<Mutex<ServerSession>>, notebook: Notebook) {
    // SUBSCRIPCION
    let subscription_label = Label::new(Some("Subscription"));

    let subscription_box = Box::new(Orientation::Vertical, 10);
    subscription_box.set_border_width(10);

    let add_topic_label = Label::new(Some("Tópico:"));
    let add_topic_entry = Entry::new();

    let add_topic_button = Button::with_label("Add Topic");

    let topic_list_store = ListStore::new(&[String::static_type()]);
    let topic_list = TreeView::with_model(&topic_list_store);

    let topic_column = TreeViewColumn::new();
    let renderer_topic = CellRendererText::new();
    TreeViewColumnExt::pack_start(&topic_column, &renderer_topic, true);
    CellLayoutExt::add_attribute(&topic_column, &renderer_topic, "text", 0);
    topic_list.append_column(&topic_column);

    let clone = server_session.clone();

    add_topic_button.connect_clicked({
        let topic_list_store = topic_list_store.clone();
        let add_topic_entry = add_topic_entry.clone();
        move |_| {
            let topic = add_topic_entry.text().to_string();
            let values = &[&topic.to_value()];
            let values_with_indices: &[(u32, &dyn ToValue)] = &[(0, values[0])];
            topic_list_store.set(&topic_list_store.append(), values_with_indices);

            let subscribe_topics = vec![SubscribeTopic {
                topic,
                qos: 0,
            }];

            let subscribe = Subscribe {
                payload: subscribe_topics,
                packet_identifier_msb: 0,
                packet_identifier_lsb: 0,
            };

            let clone_ref = &clone;
            let subscribe_ref = &subscribe;

            send_subscribe(clone_ref.clone(), subscribe_ref).expect("TODO: panic message");
        }
    });

    subscription_box.add(&add_topic_label);
    subscription_box.add(&add_topic_entry);
    subscription_box.add(&add_topic_button);
    subscription_box.add(&topic_list);

    let remove_topic_button = Button::with_label("Remove Topic");

    subscription_box.add(&remove_topic_button);

    let message_list_store = ListStore::new(&[String::static_type(), String::static_type()]);
    let message_list = TreeView::with_model(&message_list_store);

    let message_column = TreeViewColumn::new();
    let renderer_message = CellRendererText::new();
    TreeViewColumnExt::pack_start(&message_column, &renderer_message, true);
    CellLayoutExt::add_attribute(&message_column, &renderer_message, "text", 0);
    message_list.append_column(&message_column);

    subscription_box.add(&message_list);

    let clone = server_session.clone();

    remove_topic_button.connect_clicked({
        move |_| {
            let (selected_rows, _) = topic_list.selection().selected_rows();
            for path in &selected_rows {
                let iter = topic_list_store.iter(path).unwrap();
                let topic_value = topic_list_store.value(&iter, 0).get::<String>().unwrap();
                topic_list_store.remove(&iter);

                let unsubscribe_topics = vec![UnsubscribeTopic {
                    topic_filter: topic_value
                }];

                let unsubscribe = Unsubscribe {
                    payload: unsubscribe_topics,
                    packet_identifier_msb: 0,
                    packet_identifier_lsb: 10,
                };

                let clone_ref = &clone;
                let unsubscribe_ref = &unsubscribe;

                send_unsubscribe(clone_ref.clone(), unsubscribe_ref).expect("TODO: panic message");
            }
        }
    });

    let scrolled_window = ScrolledWindow::new(None::<&Adjustment>, None::<&Adjustment>);
    scrolled_window.add(&message_list);
    scrolled_window.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);

    subscription_box.add(&scrolled_window);

    // Spawn a new thread to listen for incoming messages and add them to the message list
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        let server_session = server_session.as_ref().lock().ok().unwrap();
        if let Ok(message) = server_session.publish_receiver.try_recv() {
            // Add the message to the message_list_store
            let values = &[&String::from_utf8(message.payload.clone()).unwrap(), &message.topic_name];
            let values_with_indices: &[(u32, &dyn ToValue)] = &[(0, values[0]), (1, values[1])];
            message_list_store.set(&message_list_store.append(), values_with_indices);

            let puback = Puback {
                packet_identifier_msb: message.packet_identifier_msb,
                packet_identifier_lsb: message.packet_identifier_lsb,
            };

            let puback_ref = &puback;

            puback_ref.write_to(&mut server_session.tcp_stream.borrow()).expect("TODO: panic message");
        }
        Continue(true)
    });

    notebook.append_page(&subscription_box, Some(&subscription_label));
}

