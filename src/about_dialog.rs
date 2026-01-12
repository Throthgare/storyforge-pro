use eframe::egui;

pub struct AboutDialog {
    pub visible: bool,
    pub current_tab: AboutTab,
    pub show_license: bool,
    pub show_third_party: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AboutTab {
    About,
    Credits,
    License,
    ThirdParty,
    Updates,
}

impl Default for AboutDialog {
    fn default() -> Self {
        Self {
            visible: false,
            current_tab: AboutTab::About,
            show_license: false,
            show_third_party: false,
        }
    }
}

impl AboutDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show_dialog(&mut self, ctx: &egui::Context) -> bool {
        if !self.visible {
            return false;
        }

        let mut open = true;

        egui::Window::new("About StoryForge Pro")
            .default_width(600.0)
            .default_height(500.0)
            .resizable(true)
            .show(ctx, |ui| {
                // Header with logo and title
                ui.horizontal(|ui| {
                    // Placeholder for logo
                    ui.vertical(|ui| {
                        ui.label("📚");
                        ui.label("StoryForge Pro");
                    });

                    ui.separator();

                    ui.vertical(|ui| {
                        ui.heading("StoryForge Pro");
                        ui.label("Version 3.0.0");
                        ui.label("Rust Edition");
                        ui.label("© 2024 The Aetherial Team");
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.hyperlink_to("Website", "https://www.storyforge.pro");
                        ui.separator();
                        ui.hyperlink_to("GitHub", "https://github.com/storyforge/storyforge");
                    });
                });

                ui.separator();

                // Tabs
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.current_tab, AboutTab::About, "About");
                    ui.selectable_value(&mut self.current_tab, AboutTab::Credits, "Credits");
                    ui.selectable_value(&mut self.current_tab, AboutTab::License, "License");
                    ui.selectable_value(&mut self.current_tab, AboutTab::ThirdParty, "Third Party");
                    ui.selectable_value(&mut self.current_tab, AboutTab::Updates, "Updates");
                });

                ui.separator();

                // Content area
                egui::ScrollArea::vertical().show(ui, |ui| match self.current_tab {
                    AboutTab::About => self.show_about_tab(ui),
                    AboutTab::Credits => self.show_credits_tab(ui),
                    AboutTab::License => self.show_license_tab(ui),
                    AboutTab::ThirdParty => self.show_third_party_tab(ui),
                    AboutTab::Updates => self.show_updates_tab(ui),
                });

                ui.separator();

                // Bottom buttons
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            open = false;
                        }

                        if ui.button("Check for Updates").clicked() {
                            // Check for updates
                        }

                        if ui.button("Export Diagnostics").clicked() {
                            // Export diagnostics info
                        }
                    });
                });
            });

        self.visible = open;
        self.visible
    }

    fn show_about_tab(&self, ui: &mut egui::Ui) {
        ui.heading("About StoryForge Pro");
        ui.separator();

        ui.label("StoryForge Pro is a comprehensive story writing application designed for authors, novelists, and storytellers. It combines powerful writing tools with visual planning capabilities to help you create compelling narratives.");

        ui.add_space(16.0);

        ui.heading("Key Features");
        ui.separator();

        let features = vec![
            "Visual node-based story planning",
            "Rich text editor with multiple writing modes",
            "Advanced spell checking and grammar tools",
            "Research organization system",
            "Version control and snapshots",
            "Multiple export formats",
            "Cross-platform support (Windows, macOS, Linux)",
            "Dark and light themes with customization",
            "Touch and tablet optimizations",
            "Extensible plugin system",
        ];

        for feature in features {
            ui.label(egui::RichText::new(format!("• {}", feature)));
        }

        ui.add_space(16.0);

        ui.heading("Technical Information");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Build:");
            ui.monospace("2024.01.15.1430");
        });

        ui.horizontal(|ui| {
            ui.label("Architecture:");
            ui.monospace("Rust + EGUI");
        });

        ui.horizontal(|ui| {
            ui.label("Memory Management:");
            ui.monospace("Rust Ownership System");
        });

        ui.horizontal(|ui| {
            ui.label("Graphics:");
            ui.monospace("Hardware Accelerated");
        });

        ui.add_space(16.0);

        ui.heading("System Requirements");
        ui.separator();

        ui.label("Minimum:");
        ui.label(egui::RichText::new(
            "• Operating System: Windows 10, macOS 10.14, or Linux (Ubuntu 20.04+)",
        ));
        ui.label(egui::RichText::new("• Processor: Dual-core 2.0 GHz"));
        ui.label(egui::RichText::new("• Memory: 4 GB RAM"));
        ui.label(egui::RichText::new("• Storage: 500 MB available space"));
        ui.label(egui::RichText::new("• Graphics: OpenGL 3.3 compatible"));

        ui.add_space(8.0);

        ui.label("Recommended:");
        ui.label(egui::RichText::new(
            "• Operating System: Windows 11, macOS 12, or Linux (Ubuntu 22.04+)",
        ));
        ui.label(egui::RichText::new("• Processor: Quad-core 3.0 GHz"));
        ui.label(egui::RichText::new("• Memory: 8 GB RAM"));
        ui.label(egui::RichText::new("• Storage: 2 GB available space"));
        ui.label(egui::RichText::new(
            "• Graphics: OpenGL 4.0 compatible or Metal/Vulkan",
        ));
    }

    fn show_credits_tab(&self, ui: &mut egui::Ui) {
        ui.heading("Credits");
        ui.separator();

        ui.heading("Core Team");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Lead Developer:");
            ui.label("The Aetherial Team");
        });

        ui.horizontal(|ui| {
            ui.label("UI/UX Design:");
            ui.label("Creative Design Team");
        });

        ui.horizontal(|ui| {
            ui.label("Quality Assurance:");
            ui.label("QA Team");
        });

        ui.horizontal(|ui| {
            ui.label("Documentation:");
            ui.label("Technical Writers");
        });

        ui.add_space(16.0);

        ui.heading("Special Thanks");
        ui.separator();

        ui.label(
            "We'd like to thank everyone who contributed to the development of StoryForge Pro:",
        );

        ui.add_space(8.0);

        let contributors = vec![
            "Beta testers who provided valuable feedback",
            "The open-source community for inspiration and tools",
            "Writing community members who shaped feature requirements",
            "Translation volunteers for internationalization support",
            "Accessibility advocates for inclusive design guidance",
        ];

        for contributor in &contributors {
            ui.label(egui::RichText::new(format!("• {}", contributor)));
        }

        ui.add_space(16.0);

        ui.heading("Acknowledgments");
        ui.separator();

        ui.label("StoryForge Pro is built with the following technologies:");
        ui.label(egui::RichText::new(
            "• Rust programming language and ecosystem",
        ));
        ui.label(egui::RichText::new("• EGUI framework for user interface"));
        ui.label(egui::RichText::new("• Serde for serialization"));
        ui.label(egui::RichText::new("• Open source libraries and tools"));
        ui.label(egui::RichText::new(
            "• Community feedback and contributions",
        ));

        ui.add_space(16.0);

        ui.horizontal(|ui| {
            ui.label("Contact:");
            ui.hyperlink_to(
                "realmselection@gmail.com",
                "mailto:realmselection@gmail.com",
            );
        });
    }

    fn show_license_tab(&self, ui: &mut egui::Ui) {
        ui.heading("License");
        ui.separator();

        ui.heading("StoryForge Pro License");
        ui.separator();

        ui.label("Copyright © 2024 The Aetherial Team");

        ui.add_space(8.0);

        ui.label("This software is licensed under the terms of the StoryForge Pro License Agreement. By using this software, you agree to be bound by the terms of this license.");

        ui.add_space(16.0);

        ui.heading("Summary of Terms");
        ui.separator();

        ui.label(egui::RichText::new("• Permitted Use: You may install and use StoryForge Pro on your personal computers for writing and creative purposes."));
        ui.label(egui::RichText::new("• Commercial Use: Stories and content created with StoryForge Pro remain your property and may be used commercially."));
        ui.label(egui::RichText::new("• Restrictions: You may not redistribute, sublicense, or reverse-engineer the software."));
        ui.label(egui::RichText::new(
            "• Updates: License includes free updates for the purchased major version.",
        ));
        ui.label(egui::RichText::new(
            "• Support: Technical support is provided via email and community forums.",
        ));

        ui.add_space(16.0);

        ui.heading("Full License Text");
        ui.separator();

        let license_text = r#"STORYFORGE PRO LICENSE AGREEMENT

This License Agreement ("License") is a legal agreement between you (either an individual or a single entity) and The Aetherial Team for the StoryForge Pro software product ("Software"), which includes computer software and may include associated media, printed materials, and online or electronic documentation.

BY INSTALLING, COPYING, OR OTHERWISE USING THE SOFTWARE, YOU AGREE TO BE BOUND BY THE TERMS OF THIS LICENSE. IF YOU DO NOT AGREE TO THE TERMS OF THIS LICENSE, DO NOT INSTALL OR USE THE SOFTWARE.

1. LICENSE GRANT
The Aetherial Team grants you the right to install and use copies of the Software on your personal computers for writing and creative purposes.

2. OWNERSHIP
The Software is owned by The Aetherial Team and is protected by copyright laws and international treaty provisions. You must treat the Software like any other copyrighted material.

3. RESTRICTIONS
You may not: (a) distribute, sublicense, rent, lease, or loan the Software; (b) reverse engineer, decompile, or disassemble the Software; (c) remove any proprietary notices or labels from the Software.

4. CONTENT OWNERSHIP
All stories, content, and creative works created using the Software remain your property and may be used commercially without additional royalties or fees.

5. TERMINATION
This License is effective until terminated. Your rights under this License will terminate automatically if you fail to comply with any term of this License.

6. LIMITED WARRANTY
The Software is provided "AS IS" without warranty of any kind, either express or implied, including without limitation any implied warranties of merchantability, fitness for a particular purpose, or noninfringement.

7. LIMITATION OF LIABILITY
In no event shall The Aetherial Team be liable for any damages whatsoever arising out of the use or inability to use this Software.

This License constitutes the entire agreement between you and The Aetherial Team regarding the Software."#;

        egui::ScrollArea::vertical()
            .max_height(200.0)
            .show(ui, |ui| {
                ui.monospace(license_text);
            });
    }

    fn show_third_party_tab(&self, ui: &mut egui::Ui) {
        ui.heading("Third-Party Licenses");
        ui.separator();

        ui.label("StoryForge Pro uses the following third-party software components:");

        ui.add_space(16.0);

        let dependencies = vec![
            (
                "Rust Programming Language",
                "Apache-2.0 WITH LLVM-exception",
                "https://www.rust-lang.org/",
            ),
            ("EGUI", "MIT", "https://github.com/emilk/egui"),
            ("Serde", "MIT OR Apache-2.0", "https://serde.rs/"),
            ("Tokio", "MIT", "https://tokio.rs/"),
            ("Clap", "MIT OR Apache-2.0", "https://clap.rs/"),
            ("Log", "MIT OR Apache-2.0", "https://docs.rs/log/"),
            (
                "Env_logger",
                "MIT OR Apache-2.0",
                "https://docs.rs/env_logger/",
            ),
            ("Anyhow", "MIT OR Apache-2.0", "https://docs.rs/anyhow/"),
            (
                "Thiserror",
                "MIT OR Apache-2.0",
                "https://docs.rs/thiserror/",
            ),
            ("Chrono", "MIT OR Apache-2.0", "https://docs.rs/chrono/"),
        ];

        egui::Grid::new("third_party_grid")
            .num_columns(3)
            .show(ui, |ui| {
                ui.heading("Component");
                ui.heading("License");
                ui.heading("Website");
                ui.end_row();

                for &(name, license, url) in &dependencies {
                    ui.label(name);
                    ui.label(license);
                    ui.hyperlink_to("Website", url);
                    ui.end_row();
                }
            });

        ui.add_space(16.0);

        ui.heading("Full License Texts");
        ui.separator();

        ui.label("The full license texts for all third-party components can be found in the 'licenses' directory of your StoryForge Pro installation, or viewed online at the respective project websites.");

        ui.add_space(8.0);

        if ui.button("Open Licenses Directory").clicked() {
            // Open the licenses directory
        }

        ui.add_space(16.0);

        ui.heading("Attribution");
        ui.separator();

        ui.label("StoryForge Pro includes artwork, icons, and design elements from the following sources:");

        ui.label(egui::RichText::new("• Font Awesome Icons - CC BY 4.0"));
        ui.label(egui::RichText::new(
            "• Inter Font - SIL Open Font License 1.1",
        ));
        ui.label(egui::RichText::new("• Material Design Icons - Apache-2.0"));
        ui.label(egui::RichText::new(
            "• Sample textures and graphics - Various open source licenses",
        ));
    }

    fn show_updates_tab(&self, ui: &mut egui::Ui) {
        ui.heading("Update Information");
        ui.separator();

        ui.heading("Current Version");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Version:");
            ui.monospace("3.0.0");
        });

        ui.horizontal(|ui| {
            ui.label("Build:");
            ui.monospace("2024.01.15.1430");
        });

        ui.horizontal(|ui| {
            ui.label("Channel:");
            ui.monospace("Stable");
        });

        ui.add_space(16.0);

        ui.heading("Recent Updates");
        ui.separator();

        ui.label("Version 3.0.0 (Current Release)");
        ui.label(egui::RichText::new(
            "• Complete Rust rewrite for improved performance",
        ));
        ui.label(egui::RichText::new("• New touch and tablet optimizations"));
        ui.label(egui::RichText::new(
            "• Enhanced theme system with customization",
        ));
        ui.label(egui::RichText::new("• Improved keyboard shortcut system"));
        ui.label(egui::RichText::new("• Better accessibility support"));
        ui.label(egui::RichText::new(
            "• Fixed critical memory leak in large documents",
        ));

        ui.add_space(8.0);

        ui.label("Version 2.5.0");
        ui.label(egui::RichText::new("• Added research organization system"));
        ui.label(egui::RichText::new("• New export formats (PDF, DOCX)"));
        ui.label(egui::RichText::new(
            "• Improved spell checking with custom dictionaries",
        ));

        ui.add_space(8.0);

        ui.label("Version 2.4.0");
        ui.label(egui::RichText::new(
            "• Advanced find and replace with regex",
        ));
        ui.label(egui::RichText::new("• Auto-save and backup system"));
        ui.label(egui::RichText::new(
            "• Performance optimizations for large projects",
        ));

        ui.add_space(16.0);

        ui.heading("Update Channels");
        ui.separator();

        ui.label("Choose how you receive updates:");

        ui.radio_value(
            &mut false,
            true,
            "Stable Channel - Recommended for most users",
        );
        ui.label("   Thoroughly tested updates with proven stability");

        ui.radio_value(
            &mut false,
            false,
            "Beta Channel - Early access to new features",
        );
        ui.label("   Get updates before general release (may contain bugs)");

        ui.radio_value(
            &mut false,
            false,
            "Development Channel - Latest features and fixes",
        );
        ui.label("   For advanced users and testers (may be unstable)");

        ui.add_space(16.0);

        ui.horizontal(|ui| {
            if ui.button("Check for Updates").clicked() {
                // Check for updates
            }

            if ui.button("Update Settings").clicked() {
                // Open update settings
            }

            if ui.button("View Update History").clicked() {
                // View full update history
            }
        });
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }
}

pub struct HelpSystem {
    pub visible: bool,
    pub current_page: HelpPage,
    pub search_query: String,
}

#[derive(Clone, PartialEq, Eq)]
pub enum HelpPage {
    Welcome,
    UserGuide,
    QuickStart,
    Features,
    Troubleshooting,
    FAQ,
    Contact,
}

impl Default for HelpSystem {
    fn default() -> Self {
        Self {
            visible: false,
            current_page: HelpPage::Welcome,
            search_query: String::new(),
        }
    }
}

impl HelpSystem {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show_help(&mut self, ctx: &egui::Context) -> bool {
        if !self.visible {
            return false;
        }

        let mut open = self.visible;
        let mut search_query = self.search_query.clone();

        egui::Window::new("StoryForge Pro Help")
            .default_width(800.0)
            .default_height(600.0)
            .resizable(true)
            .show(ctx, |ui| {
                // Search bar
                ui.horizontal(|ui| {
                    ui.label("🔍");
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut search_query)
                            .hint_text("Search help...")
                            .desired_width(200.0),
                    );

                    if ui.button("Search").clicked() || response.lost_focus() {
                        // Perform search
                    }
                });

                ui.separator();

                // Sidebar navigation
                ui.horizontal(|ui| {
                    // Navigation panel
                    egui::ScrollArea::vertical()
                        .max_width(200.0)
                        .show(ui, |ui| {
                            ui.heading("Contents");

                            if ui
                                .selectable_label(self.current_page == HelpPage::Welcome, "Welcome")
                                .clicked()
                            {
                                self.current_page = HelpPage::Welcome;
                            }

                            if ui
                                .selectable_label(
                                    self.current_page == HelpPage::QuickStart,
                                    "Quick Start",
                                )
                                .clicked()
                            {
                                self.current_page = HelpPage::QuickStart;
                            }

                            ui.collapsing("User Guide", |ui| {
                                if ui
                                    .selectable_label(
                                        self.current_page == HelpPage::UserGuide,
                                        "Getting Started",
                                    )
                                    .clicked()
                                {
                                    self.current_page = HelpPage::UserGuide;
                                }

                                if ui
                                    .selectable_label(
                                        self.current_page == HelpPage::Features,
                                        "Features",
                                    )
                                    .clicked()
                                {
                                    self.current_page = HelpPage::Features;
                                }
                            });

                            ui.collapsing("Support", |ui| {
                                if ui
                                    .selectable_label(
                                        self.current_page == HelpPage::Troubleshooting,
                                        "Troubleshooting",
                                    )
                                    .clicked()
                                {
                                    self.current_page = HelpPage::Troubleshooting;
                                }

                                if ui
                                    .selectable_label(self.current_page == HelpPage::FAQ, "FAQ")
                                    .clicked()
                                {
                                    self.current_page = HelpPage::FAQ;
                                }

                                if ui
                                    .selectable_label(
                                        self.current_page == HelpPage::Contact,
                                        "Contact",
                                    )
                                    .clicked()
                                {
                                    self.current_page = HelpPage::Contact;
                                }
                            });
                        });

                    ui.separator();

                    // Content area
                    egui::ScrollArea::vertical().show(ui, |ui| match self.current_page {
                        HelpPage::Welcome => self.show_welcome_content(ui),
                        HelpPage::UserGuide => self.show_user_guide_content(ui),
                        HelpPage::QuickStart => self.show_quick_start_content(ui),
                        HelpPage::Features => self.show_features_content(ui),
                        HelpPage::Troubleshooting => self.show_troubleshooting_content(ui),
                        HelpPage::FAQ => self.show_faq_content(ui),
                        HelpPage::Contact => self.show_contact_content(ui),
                    });
                });

                ui.separator();

                // Bottom navigation
                ui.horizontal(|ui| {
                    if ui.button("◀ Previous").clicked() {
                        // Go to previous page
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            open = false;
                        }

                        if ui.button("Next ▶").clicked() {
                            // Go to next page
                        }
                    });
                });
            });

        self.search_query = search_query;
        self.visible = open;
        open
    }

    fn show_welcome_content(&self, ui: &mut egui::Ui) {
        ui.heading("Welcome to StoryForge Pro");
        ui.separator();

        ui.label("Welcome to StoryForge Pro, your comprehensive story writing companion!");

        ui.add_space(16.0);

        ui.heading("What can StoryForge Pro help you with?");
        ui.label(egui::RichText::new(
            "• Plan your story with visual node-based diagrams",
        ));
        ui.label(egui::RichText::new(
            "• Write with powerful text editing tools and multiple writing modes",
        ));
        ui.label(egui::RichText::new(
            "• Organize your research with character profiles, locations, and notes",
        ));
        ui.label(egui::RichText::new(
            "• Export your work in multiple professional formats",
        ));
        ui.label(egui::RichText::new(
            "• Track your progress with writing statistics and goals",
        ));

        ui.add_space(16.0);

        ui.heading("Getting Started");
        ui.label("1. Create a new project or open an existing one");
        ui.label("2. Use the Plot view to plan your story structure");
        ui.label("3. Switch to Writing view to compose your narrative");
        ui.label("4. Use Research view to organize your world-building");
        ui.label("5. Export your finished work when ready");

        ui.add_space(16.0);

        if ui.button("Start Quick Start Guide").clicked() {
            // Start quick start
        }
    }

    fn show_user_guide_content(&self, ui: &mut egui::Ui) {
        ui.heading("User Guide");
        ui.separator();

        ui.label("This is the comprehensive user guide for StoryForge Pro.");
        // Add detailed user guide content here
    }

    fn show_quick_start_content(&self, ui: &mut egui::Ui) {
        ui.heading("Quick Start Guide");
        ui.separator();

        ui.label("Get up and running with StoryForge Pro in minutes!");
        // Add quick start content here
    }

    fn show_features_content(&self, ui: &mut egui::Ui) {
        ui.heading("Features Overview");
        ui.separator();

        ui.label("Learn about all the powerful features StoryForge Pro offers.");
        // Add features overview here
    }

    fn show_troubleshooting_content(&self, ui: &mut egui::Ui) {
        ui.heading("Troubleshooting");
        ui.separator();

        ui.label("Solutions to common problems and issues.");
        // Add troubleshooting content here
    }

    fn show_faq_content(&self, ui: &mut egui::Ui) {
        ui.heading("Frequently Asked Questions");
        ui.separator();

        ui.label("Find answers to the most common questions about StoryForge Pro.");
        // Add FAQ content here
    }

    fn show_contact_content(&self, ui: &mut egui::Ui) {
        ui.heading("Contact Support");
        ui.separator();

        ui.label("Get help from the StoryForge Pro team.");

        ui.add_space(16.0);

        ui.heading("Support Channels");
        ui.label(egui::RichText::new("• Email: realmselection@gmail.com"));
        ui.label(egui::RichText::new(
            "• Community Forum: https://forum.storyforge.pro",
        ));
        ui.label(egui::RichText::new(
            "• Discord Server: https://discord.gg/storyforge",
        ));

        ui.add_space(16.0);

        ui.heading("Before Contacting Support");
        ui.label(egui::RichText::new("• Check the troubleshooting guide"));
        ui.label(egui::RichText::new("• Search the FAQ for similar issues"));
        ui.label(egui::RichText::new(
            "• Include your version number and system information",
        ));
        ui.label(egui::RichText::new(
            "• Provide detailed steps to reproduce the issue",
        ));
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }
}
