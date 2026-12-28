#![forbid(unsafe_code)]

slint::slint! {
    import { Button, LineEdit } from "std-widgets.slint";

    export component MainWindow inherits Window {
        title: "Visual OS Studio — Slint Spike";
        width: 1100px;
        height: 720px;
        background: #20242b;

        in-out property <string> selected: "";
        in-out property <string> element_text: "Preview Button";

        HorizontalLayout {
            spacing: 8px;
            padding: 8px;

            Rectangle {
                width: 190px;
                background: #292f38;
                VerticalLayout {
                    padding: 12px;
                    spacing: 10px;
                    Text { text: "Toolbox"; color: #ffffff; font-size: 18px; }
                    Button {
                        text: "＋ Button";
                        clicked => {
                            root.selected = "Button";
                            root.element_text = "Button";
                        }
                    }
                    Button {
                        text: "＋ Label";
                        clicked => {
                            root.selected = "Label";
                            root.element_text = "Label";
                        }
                    }
                }
            }

            Rectangle {
                background: #303741;
                VerticalLayout {
                    padding: 16px;
                    spacing: 12px;
                    Text { text: "Design Surface"; color: #ffffff; font-size: 18px; }
                    Rectangle {
                        background: #f4f5f7;
                        border-radius: 6px;
                        VerticalLayout {
                            alignment: center;
                            spacing: 12px;
                            Button {
                                text: "Preview Button";
                                clicked => {
                                    root.selected = "Button";
                                    root.element_text = "Preview Button";
                                }
                            }
                            TouchArea {
                                width: 150px;
                                height: 32px;
                                clicked => {
                                    root.selected = "Label";
                                    root.element_text = "Preview Label";
                                }
                                Text {
                                    text: "Preview Label";
                                    color: #20242b;
                                    font-size: 16px;
                                }
                            }
                        }
                    }
                }
            }

            Rectangle {
                width: 240px;
                background: #292f38;
                VerticalLayout {
                    padding: 12px;
                    spacing: 10px;
                    Text { text: "Properties"; color: #ffffff; font-size: 18px; }
                    Text {
                        text: "Selected: " + (root.selected == "" ? "None" : root.selected);
                        color: #ffffff;
                    }
                    Text { text: "Text"; color: #d7dce2; }
                    LineEdit {
                        text: root.element_text;
                        edited(value) => { root.element_text = value; }
                    }
                }
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    window.run()
}
