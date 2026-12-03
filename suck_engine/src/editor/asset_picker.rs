// use std::{cell::RefCell, rc::{Rc, Weak}};
// use crate::assets::{AssetRef, AssetStorage, ShaderAsset};

// #[derive(Debug, Clone, Copy, PartialEq, Eq)]
// pub enum AssetKindTag {
//     Shader,
// }

// #[derive(Debug, Clone)]
// struct PickerRequest {
//     target_id: egui::Id,
//     kind: AssetKindTag,
//     search: String,
// }

// #[derive(Clone)]
// enum PickerResult {
//     None,
//     Shader(Weak<RefCell<ShaderAsset>>),
// }

// #[derive(Clone)]
// struct PickerResponse {
//     target_id: egui::Id,
//     result: PickerResult,
// }

// pub struct AssetPicker;

// impl AssetPicker {
//     pub fn open(ui: &egui::Ui, target_id: egui::Id, kind: AssetKindTag) {
//         ui.data_mut(|d| {
//             d.insert_temp(
//                 egui::Id::new("asset_picker_req"),
//                 PickerRequest { target_id, kind, search: String::new() },
//             );
//         });
//     }

//     pub fn take_shader(ui: &egui::Ui, target_id: egui::Id) -> Option<Weak<RefCell<ShaderAsset>>> {
//         ui.data_mut(|d| {
//             let resp: Option<PickerResponse> = d.get_temp(egui::Id::new("asset_picker_res"));
//             if let Some(r) = resp {
//                 if r.target_id == target_id {
//                     d.remove::<PickerResponse>(egui::Id::new("asset_picker_res"));
//                     return match r.result {
//                         PickerResult::None => Some(Weak::new()),
//                         PickerResult::Shader(w) => Some(w),
//                     };
//                 }
//             }
//             None
//         })
//     }

//     pub fn show(ui: &egui::Ui, assets: &AssetStorage) {
//         let mut req: Option<PickerRequest> =
//             ui.data_mut(|d| d.get_temp(egui::Id::new("asset_picker_req")));
//         let Some(ref mut state) = req else { return };

//         let mut open = true;
//         let mut chosen: Option<PickerResult> = None;

//         egui::Window::new("Select Asset")
//             .open(&mut open)
//             .collapsible(false)
//             .resizable(true)
//             .default_size([260.0, 300.0])
//             .show(ui.ctx(), |ui| {
//                 ui.horizontal(|ui| {
//                     ui.label("Search:");
//                     ui.text_edit_singleline(&mut state.search);
//                 });
//                 ui.separator();

//                 if ui.selectable_label(false, "None").clicked() {
//                     chosen = Some(PickerResult::None);
//                 }

//                 let filter = state.search.to_lowercase();
//                 match state.kind {
//                     AssetKindTag::Shader => {
//                         for rc in &assets.shaders {
//                             let name = rc.borrow().name.clone();
//                             if !filter.is_empty() && !name.to_lowercase().contains(&filter) {
//                                 continue;
//                             }
//                             if ui.selectable_label(false, &name).clicked() {
//                                 chosen = Some(PickerResult::Shader(Rc::downgrade(rc)));
//                             }
//                         }
//                     }
//                 }
//             });

//         ui.data_mut(|d| {
//             if let Some(result) = chosen {
//                 d.insert_temp(
//                     egui::Id::new("asset_picker_res"),
//                     PickerResponse { target_id: state.target_id, result },
//                 );
//                 d.remove::<PickerRequest>(egui::Id::new("asset_picker_req"));
//             } else if !open {
//                 d.remove::<PickerRequest>(egui::Id::new("asset_picker_req"));
//             } else {
//                 d.insert_temp(egui::Id::new("asset_picker_req"), state.clone());
//             }
//         });
//     }
// }
