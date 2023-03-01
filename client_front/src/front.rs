extern crate core;

use gtk::{prelude::*, Button, Box, CellRendererText, Label, ListStore, Notebook, Orientation, ScrolledWindow, TreeView, TreeViewColumn, TextView, Entry, ListBox, ListBoxRow, Adjustment, glib};
use std::rc::Rc;
use crate::server_client::ServerSession;
use crate::menu::{send_connect, send_unsubscribe};
use crate::menu::send_publish;
use crate::menu::send_subscribe;
use structs::connect::Connect;
use gtk::traits::TreeViewColumnExt;

use std::{
    net::TcpStream,
    sync::{Arc, Mutex},
};
use structs::publish::Publish;
use structs::subscribe::{Subscribe, SubscribeTopic};
use structs::unsubscribe::{Unsubscribe, UnsubscribeTopic};


pub(crate) fn make_front(server_session: Arc<Mutex<ServerSession>>) {
    // Initialize GTK
    gtk::init().unwrap();

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Hola, GTK!");
    window.set_default_size(350, 70);

    let notebook = Notebook::new();
    window.set_child(Some(&notebook));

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
    let last_will_message_label = Label::new(Some("Last Will Message:"));
    let last_will_message_entry = Entry::new();

    let clone = server_session.clone();

    let connect_button = Button::with_label("Conectar");
    connect_button.connect_clicked({
        let ip_entry = ip_entry.clone();
        let port_entry = port_entry.clone();
        let client_id_entry = client_id_entry.clone();
        let username_entry = username_entry.clone();
        let password_entry = password_entry.clone();
        let last_will_topic_entry = last_will_topic_entry.clone();
        let last_will_message_entry = last_will_message_entry.clone();
        move |_| {
            let connect = Connect {
                protocol: "MQTT".to_string(),
                protocol_level: 4,
                username: Some(username_entry.text().to_string()),
                password: Some(password_entry.text().to_string().into_bytes()),
                clean_session: false,
                keep_alive: 0,
                client_id: client_id_entry.text().to_string(),
                will_retain: false,
                will_topic: Some(last_will_topic_entry.text().to_string()),
                will_message: Some(last_will_message_entry.text().to_string().into_bytes()),
                qos: 0,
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
    connect_page.pack_start(&connect_button, false, false, 0);

    notebook.append_page(&connect_page, Some(&Label::new(Some("Conexión"))));

    // SUBSCRIPCION 2

    let subscription_label = Label::new(Some("Subscription 2"));
    // notebook.append_page(&subscription_label, None::<&gtk::Widget>);

    let subscription_box = Box::new(Orientation::Vertical, 10);
    subscription_box.set_border_width(10);

    let add_topic_entry = TextView::new();
    let add_topic_entry_buffer = add_topic_entry.buffer().unwrap();
    add_topic_entry_buffer.set_text("Add a topic to subscribe to");

    let add_topic_button = Button::with_label("Add Topic");

    let topic_list_store = ListStore::new(&[String::static_type(), bool::static_type()]);
    let topic_list = TreeView::with_model(&topic_list_store);

    let topic_column = TreeViewColumn::new();
    let renderer_topic = CellRendererText::new();
    TreeViewColumnExt::pack_start(&topic_column, &renderer_topic, true);
    CellLayoutExt::add_attribute(&topic_column, &renderer_topic, "text", 0);
    topic_list.append_column(&topic_column);

    let active_column = TreeViewColumn::new();
    let renderer_active = CellRendererText::new();
    TreeViewColumnExt::pack_start(&active_column, &renderer_active, true);
    CellLayoutExt::add_attribute(&active_column, &renderer_active, "text", 0);
    topic_list.append_column(&active_column);

    let scrolled_window = ScrolledWindow::new(None::<&Adjustment>, None::<&Adjustment>);
    scrolled_window.add(&topic_list);
    scrolled_window.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);

    subscription_box.add(&add_topic_entry);
    subscription_box.add(&add_topic_button);
    subscription_box.add(&scrolled_window);

    let remove_topic_button = Button::with_label("Remove Topic");

    subscription_box.add(&remove_topic_button);

    let message_list_store = ListStore::new(&[String::static_type(), String::static_type()]);
    let message_list = TreeView::with_model(&message_list_store);

    let message_column = TreeViewColumn::new();
    let renderer_message = CellRendererText::new();
    TreeViewColumnExt::pack_start(&message_column, &renderer_message, true);
    CellLayoutExt::add_attribute(&message_column, &renderer_message, "text", 0);
    message_list.append_column(&message_column);

    let topic_message_column = TreeViewColumn::new();
    let renderer_topic_message = CellRendererText::new();
    TreeViewColumnExt::pack_start(&topic_message_column, &renderer_topic_message, true);
    CellLayoutExt::add_attribute(&topic_message_column, &renderer_topic_message, "text", 0);
    message_list.append_column(&topic_message_column);

    let message_scrolled_window = ScrolledWindow::new(None::<&Adjustment>, None::<&Adjustment>);
    message_scrolled_window.add(&message_list);
    message_scrolled_window.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);

    subscription_box.add(&message_scrolled_window);

    let clone = server_session.clone();

    add_topic_button.connect_clicked({
        let topic_list_store = topic_list_store.clone();
        let add_topic_entry_buffer = add_topic_entry_buffer.clone();
        move |_| {
            let topic = add_topic_entry_buffer.text(&add_topic_entry_buffer.start_iter(), &add_topic_entry_buffer.end_iter(), true).unwrap().to_string();
            let values = &[&topic.to_value(), &true.to_value()];
            let values_with_indices: &[(u32, &dyn ToValue)] = &[(0, values[0]), (1, values[1])];
            topic_list_store.set(&topic_list_store.append(), values_with_indices);

            let mut subscribe_topics = Vec::new();


            // acquire the lock and push the new topic
            //let mut topics = subscribe_topics.lock().unwrap();
            subscribe_topics.push(SubscribeTopic {
                topic_filter: topic,
                qos: 0,
            });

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

    let clone = server_session.clone();

    remove_topic_button.connect_clicked({
        let topic_list = topic_list.clone();
        let topic_list_store = topic_list_store.clone();
        move |_| {
            let (selected_rows, _) = topic_list.selection().selected_rows();
            for path in &selected_rows {
                let iter = topic_list_store.iter(&path).unwrap();
                let topic_value = topic_list_store.value(&iter, 0).get::<String>().unwrap();
                topic_list_store.remove(&iter);

                let mut unsubscribe_topics = Vec::new();

                unsubscribe_topics.push(UnsubscribeTopic {
                    topic_filter: topic_value
                });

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

    // Clone the message_list_store to pass into the message listener thread
    let message_list_store_clone = message_list_store.clone();


    let clone = server_session.clone();
    // Spawn a new thread to listen for incoming messages and add them to the message list
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        let server_session = clone.as_ref().lock().ok().unwrap();
        if let Ok(message) = server_session.publish_receiver.try_recv() {
            // Add the message to the message_list_store
            let values = &[&String::from_utf8(message.payload.clone()).unwrap(), &String::from_utf8(message.payload.clone()).unwrap()];
            let values_with_indices: &[(u32, &dyn ToValue)] = &[(0, values[0]), (1, values[1])];
            message_list_store_clone.set(&message_list_store_clone.append(), values_with_indices);
        }
        glib::Continue(true)
    });

    notebook.append_page(&subscription_box, Some(&subscription_label));

    window.add(&notebook);
    window.show_all();

    //app.run();
}

