//! Mouse-driven black-market catalog overlay.

use bevy::prelude::*;

use crate::director::FloorState;
use crate::progression::Wallet;
use crate::shop::{
    reroll_cost, Checkout, ShopCatalogOpen, ShopListing, ShopRerolls, ShopStock, ShopTerminal,
};

use super::style::{button_chrome, just_clicked, label, BtnTone, AMBER, CYAN, GREEN, MUTED, RED};

#[derive(Component)]
pub struct ShopUiRoot;

#[derive(Component)]
pub(super) struct ShopList;

#[derive(Component, Clone, Copy)]
pub(super) struct ShopBuyBtn(usize);

#[derive(Component)]
pub(super) struct ShopRerollBtn;

#[derive(Component)]
pub(super) struct ShopWalletText;

#[derive(Component)]
pub(super) struct ShopRerollText;

#[allow(clippy::too_many_arguments)]
pub fn shop_ui_sync(
    mut commands: Commands,
    floor: Res<FloorState>,
    catalog: Res<ShopCatalogOpen>,
    wallet: Res<Wallet>,
    stock: Res<ShopStock>,
    rerolls: Res<ShopRerolls>,
    root: Query<Entity, With<ShopUiRoot>>,
    list: Query<Entity, With<ShopList>>,
    mut last: Local<(Vec<ShopListing>, u32)>,
) {
    // Catalog only while the CRT terminal is in use.
    if !floor.is_shop || !catalog.0 {
        for e in &root {
            commands.entity(e).despawn();
        }
        last.0.clear();
        last.1 = u32::MAX;
        return;
    }

    let changed = stock.0 != last.0 || rerolls.0 != last.1;

    if root.is_empty() {
        spawn_shop_root(&mut commands, wallet.coins, reroll_cost(rerolls.0));
        // List children are filled next frame once ShopList exists.
        return;
    }

    if !changed && !list.is_empty() {
        return;
    }
    last.0 = stock.0.clone();
    last.1 = rerolls.0;

    let Ok(list_e) = list.single() else {
        return;
    };

    commands.entity(list_e).despawn_related::<Children>();
    let rows: Vec<(usize, String, u32, bool)> = stock
        .0
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let name = if g.deal {
                format!("DEAL · {}", g.offer.label())
            } else {
                g.offer.label()
            };
            (i, name, g.cost, g.deal)
        })
        .collect();
    commands.entity(list_e).with_children(|list| {
        if rows.is_empty() {
            list.spawn(label("STOCK CLEARED - REROLL OR EXIT", 14.0, MUTED));
            return;
        }
        for (index, name, cost, deal) in rows {
            let name_color = if deal { AMBER } else { GREEN };
            list.spawn((
                button_chrome(BtnTone::Primary),
                ShopBuyBtn(index),
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(48.0),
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
                    label(name, 14.0, name_color),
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

fn spawn_shop_root(commands: &mut Commands, coins: u32, reroll: u32) {
    commands
        .spawn((
            // Solid panel — translucent HUD chrome was ghosting arsenal text underneath.
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(14.0),
                top: Val::Percent(12.0),
                bottom: Val::Px(168.0),
                width: Val::Px(360.0),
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
            p.spawn(label(
                "LMB buy  ·  one DEAL per stock  ·  Esc closes",
                11.0,
                MUTED,
            ));
            p.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    flex_grow: 1.0,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ShopList,
            ));
            p.spawn((
                button_chrome(BtnTone::Danger),
                ShopRerollBtn,
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(44.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
            ))
            .with_children(|b| {
                b.spawn((
                    label(format!("REROLL STOCK  ({reroll}c)"), 14.0, RED),
                    ShopRerollText,
                ));
            });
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

pub fn shop_reroll_text(
    rerolls: Res<ShopRerolls>,
    mut q: Query<&mut Text, With<ShopRerollText>>,
) {
    let next = format!("REROLL STOCK  ({}c)", reroll_cost(rerolls.0));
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

pub fn shop_ui_reroll(
    mut checkout: Checkout,
    buttons: Query<&Interaction, (Changed<Interaction>, With<ShopRerollBtn>)>,
) {
    for interaction in &buttons {
        if !just_clicked(interaction) {
            continue;
        }
        checkout.reroll();
    }
}
