//! Mouse-driven black-market catalog overlay.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::core::{CameraFx, PlaySfx, Vitals};
use crate::director::FloorState;
use crate::progression::{Upgrades, Wallet};
use crate::shop::{buy_good, ShopCatalogOpen, ShopGood};
use crate::weapons::{Arsenal, GrenadeLoadout};

use super::style::{button_chrome, just_clicked, label, BtnTone, AMBER, CYAN, GREEN, MUTED};

#[derive(Component)]
pub struct ShopUiRoot;

#[derive(Component)]
pub(super) struct ShopList;

#[derive(Component, Clone, Copy)]
pub(super) struct ShopBuyBtn(Entity);

#[derive(Component)]
pub(super) struct ShopWalletText;

#[allow(clippy::too_many_arguments)]
pub fn shop_ui_sync(
    mut commands: Commands,
    floor: Res<FloorState>,
    catalog: Res<ShopCatalogOpen>,
    wallet: Res<Wallet>,
    goods: Query<(Entity, &ShopGood)>,
    root: Query<Entity, With<ShopUiRoot>>,
    list: Query<Entity, With<ShopList>>,
    mut last: Local<Vec<(Entity, u32)>>,
) {
    // Catalog only while the CRT terminal is in use.
    if !floor.is_shop || !catalog.0 {
        for e in &root {
            commands.entity(e).despawn();
        }
        last.clear();
        return;
    }

    let mut stock: Vec<(Entity, u32)> = goods.iter().map(|(e, g)| (e, g.cost)).collect();
    stock.sort_by_key(|(e, _)| e.to_bits());
    let changed = stock != *last;

    if root.is_empty() {
        spawn_shop_root(&mut commands, wallet.coins);
        // List children are filled next frame once ShopList exists.
        return;
    }

    if !changed && !list.is_empty() {
        return;
    }
    *last = stock;

    let Ok(list_e) = list.single() else {
        return;
    };

    commands.entity(list_e).despawn_related::<Children>();
    let rows: Vec<(Entity, String, u32)> = goods
        .iter()
        .map(|(e, g)| (e, g.offer.label(), g.cost))
        .collect();
    commands.entity(list_e).with_children(|list| {
        if rows.is_empty() {
            list.spawn(label("STOCK CLEARED - HEAD TO EXIT", 14.0, MUTED));
            return;
        }
        for (entity, name, cost) in rows {
            list.spawn((
                button_chrome(BtnTone::Primary),
                ShopBuyBtn(entity),
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(52.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    column_gap: Val::Px(10.0),
                    ..default()
                },
            ))
            .with_children(|row| {
                row.spawn((
                    label(name, 15.0, GREEN),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ));
                row.spawn(label(format!("{cost}c"), 16.0, AMBER));
                row.spawn(label("BUY", 14.0, CYAN));
            });
        }
    });
}

fn spawn_shop_root(commands: &mut Commands, coins: u32) {
    commands
        .spawn((
            // Solid panel — translucent HUD chrome was ghosting arsenal text underneath.
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(14.0),
                top: Val::Percent(18.0),
                bottom: Val::Px(168.0),
                width: Val::Px(320.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.02, 0.07, 0.04)),
            BorderColor(super::style::DIM_GREEN),
            // Escape HUD/CRT stacking so the catalog never ghosts other chrome.
            GlobalZIndex(1000),
            ShopUiRoot,
        ))
        .with_children(|p| {
            p.spawn(label("BLACK MARKET TERMINAL", 14.0, AMBER));
            p.spawn((
                label(format!("WALLET  {coins}c"), 13.0, CYAN),
                ShopWalletText,
            ));
            p.spawn(label("click an item · Esc closes terminal", 11.0, MUTED));
            p.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ShopList,
            ));
        });
}

pub fn shop_wallet_text(wallet: Res<Wallet>, mut q: Query<&mut Text, With<ShopWalletText>>) {
    let next = format!("WALLET  {}c", wallet.coins);
    for mut t in &mut q {
        if t.0 != next {
            t.0 = next.clone();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn shop_ui_buy(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    assets: Res<GameAssets>,
    mut upgrades: ResMut<Upgrades>,
    mut wallet: ResMut<Wallet>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut saw: ResMut<crate::weapons::Chainsaw>,
    mut nades: ResMut<GrenadeLoadout>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    buttons: Query<(&Interaction, &ShopBuyBtn), Changed<Interaction>>,
    goods: Query<(&ShopGood, &Transform)>,
) {
    for (interaction, btn) in &buttons {
        if !just_clicked(interaction) {
            continue;
        }
        let Ok((good, tf)) = goods.get(btn.0) else {
            continue;
        };
        // Copy needed fields before mutable borrows via buy_good.
        let good_copy = ShopGood {
            offer: good.offer,
            cost: good.cost,
        };
        let pos = tf.translation;
        let entity = btn.0;
        buy_good(
            &mut commands,
            &mut fx,
            &assets,
            entity,
            &good_copy,
            pos,
            &mut upgrades,
            &mut wallet,
            &mut vitals,
            &mut arsenal,
            &mut saw,
            &mut nades,
            &mut cam_fx,
            &mut sfx,
        );
    }
}
