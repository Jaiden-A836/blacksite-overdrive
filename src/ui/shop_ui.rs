//! Mouse-driven black-market catalog overlay.

use bevy::prelude::*;

use crate::director::FloorState;
use crate::progression::Wallet;
use crate::shop::{Checkout, ShopCatalogOpen, ShopListing, ShopStock, ShopTerminal};

use super::style::{button_chrome, just_clicked, label, BtnTone, AMBER, CYAN, GREEN, MUTED};

#[derive(Component)]
pub struct ShopUiRoot;

#[derive(Component)]
pub(super) struct ShopList;

#[derive(Component, Clone, Copy)]
pub(super) struct ShopBuyBtn(usize);

#[derive(Component)]
pub(super) struct ShopWalletText;

#[allow(clippy::too_many_arguments)]
pub fn shop_ui_sync(
    mut commands: Commands,
    floor: Res<FloorState>,
    catalog: Res<ShopCatalogOpen>,
    wallet: Res<Wallet>,
    stock: Res<ShopStock>,
    root: Query<Entity, With<ShopUiRoot>>,
    list: Query<Entity, With<ShopList>>,
    mut last: Local<Vec<ShopListing>>,
) {
    // Catalog only while the CRT terminal is in use.
    if !floor.is_shop || !catalog.0 {
        for e in &root {
            commands.entity(e).despawn();
        }
        last.clear();
        return;
    }

    let changed = stock.0 != *last;

    if root.is_empty() {
        spawn_shop_root(&mut commands, wallet.coins);
        // List children are filled next frame once ShopList exists.
        return;
    }

    if !changed && !list.is_empty() {
        return;
    }
    *last = stock.0.clone();

    let Ok(list_e) = list.single() else {
        return;
    };

    commands.entity(list_e).despawn_related::<Children>();
    let rows: Vec<(usize, String, u32)> = stock
        .0
        .iter()
        .enumerate()
        .map(|(i, g)| (i, g.offer.label(), g.cost))
        .collect();
    commands.entity(list_e).with_children(|list| {
        if rows.is_empty() {
            list.spawn(label("STOCK CLEARED - HEAD TO EXIT", 14.0, MUTED));
            return;
        }
        for (index, name, cost) in rows {
            list.spawn((
                button_chrome(BtnTone::Primary),
                ShopBuyBtn(index),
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
            p.spawn(label("LMB a row to buy | Esc closes", 11.0, MUTED));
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

pub fn shop_ui_buy(
    mut checkout: Checkout,
    buttons: Query<(&Interaction, &ShopBuyBtn), Changed<Interaction>>,
    terminals: Query<&Transform, With<ShopTerminal>>,
) {
    let fx_pos = terminals
        .iter()
        .next()
        .map(|tf| tf.translation + Vec3::Y * 1.2)
        .unwrap_or(Vec3::Y);
    for (interaction, btn) in &buttons {
        if !just_clicked(interaction) {
            continue;
        }
        checkout.buy(btn.0, fx_pos);
    }
}
