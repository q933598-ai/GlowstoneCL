use std::collections::HashMap;
use std::path::PathBuf;

use iced::widget::{
    button, canvas, column, container, image, mouse_area, row, rule, scrollable, stack, svg, text,
    text_input, toggler, Space,
};
use iced::{
    Alignment, Border, Color, ContentFit, Element, Length, Rectangle, Shadow, Vector,
};
use glowstone_core::{ClientDistribution, GameInstance, GamePlatform, InstanceState, LoaderKind};

use crate::auth::{self, DeviceCodePrompt, PollResult};
use crate::capes;
use crate::game::{self, LaunchOutcome};
use crate::modpacks;
use crate::resourcepacks;
use crate::horizon_mods;
use crate::mods;
use crate::social;
use crate::store::{self, AccountKind, AccountProfile, PersistedState};
use crate::updates::{self, UpdateEntry};

const BG: Color = Color::from_rgb8(18, 20, 24);
const SIDEBAR: Color = Color::from_rgba(0.10, 0.11, 0.14, 0.92);
const PANEL: Color = Color::from_rgba(0.13, 0.15, 0.18, 0.84);
const PANEL_LIGHT: Color = Color::from_rgba(0.18, 0.20, 0.24, 0.88);
const TEXT: Color = Color::from_rgb8(238, 241, 244);
const MUTED: Color = Color::from_rgb8(177, 184, 194);
const SUBTLE: Color = Color::from_rgb8(137, 146, 158);
const CYAN: Color = Color::from_rgb8(230, 184, 98);
const CYAN_DARK: Color = Color::from_rgba(0.30, 0.25, 0.16, 0.94);
const PURPLE: Color = Color::from_rgb8(193, 157, 112);
const GREEN: Color = Color::from_rgb8(126, 190, 139);
const ORANGE: Color = Color::from_rgb8(226, 164, 91);
const RED: Color = Color::from_rgb8(231, 116, 120);
const EDGE: Color = Color::from_rgba(0.88, 0.91, 0.96, 0.09);
const EDGE_BRIGHT: Color = Color::from_rgba(0.94, 0.76, 0.45, 0.34);
const DIVIDER: Color = Color::from_rgba(0.88, 0.91, 0.96, 0.08);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Instances,
    InstanceDetails,
    Catalog,
    ResourcePacks,
    Modpacks,
    Downloads,
    Accounts,
    Wardrobe,
    Capes,
    Settings,
    InstanceSettings,
    News,
    Social,
}

#[derive(Debug, Clone)]
enum SocialAction {
    AcceptRequest(String),
    RejectRequest(String),
    RemoveFriend(String),
    BlockUser(String),
}

#[derive(Debug, Clone)]
enum SocialInviteAction {
    Accept(String),
    Decline(String),
    Revoke(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModSource {
    Horizon,
    Modrinth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformChoice {
    Java,
    Horizon,
    HorizonOffline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionFilter {
    Release,
    Snapshot,
    Beta,
    Alpha,
}

impl From<PlatformChoice> for GamePlatform {
    fn from(value: PlatformChoice) -> Self {
        match value {
            PlatformChoice::Java => Self::Java,
            PlatformChoice::Horizon => Self::Horizon,
            PlatformChoice::HorizonOffline => Self::HorizonOffline,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    SocialServerChanged(String),
    SocialConnect,
    CopySocialCode,
    SocialSearchChanged(String),
    SocialAuthFinished(String, Result<(social::SocialClient, social::SocialUser), String>),
    SocialDashboardLoaded(Result<social::SocialDashboard, String>),
    SocialSearch,
    SocialSearchLoaded(Result<Vec<social::SocialUser>, String>),
    SocialSendRequest(String),
    SocialRequestSent(Result<social::SocialFriendRequest, String>),
    SocialRunAction(SocialAction),
    SocialActionFinished(SocialAction, Result<(), String>),
    SocialInviteFriend(String),
    SocialInviteCreated(Result<social::SocialInvite, String>),
    SocialRunInviteAction(SocialInviteAction),
    SocialInviteActionFinished(SocialInviteAction, Result<(), String>),
    SocialSetStatus(String),
    SocialSetVisibility(String),
    SocialPresenceFinished(Result<(), String>),
    SocialHeartbeat,
    SocialHeartbeatFinished(Result<(), String>),
    SelectPlatform(PlatformChoice),
    SelectClient(ClientDistribution),
    SelectLoader(LoaderKind),
    SearchChanged(String),
    InstanceNameChanged(String),
    InstanceDescriptionChanged(String),
    CreateMemoryMinChanged(String),
    CreateMemoryMaxChanged(String),
    CreateJavaPathChanged(String),
    PickCreateJava,
    CreateJavaPicked(Option<String>),
    JavaRuntimeSourceChanged(store::JavaRuntimeSource),
    JavaDefaultPathChanged(String),
    PickDefaultJava,
    DefaultJavaPicked(Option<String>),
    JavaDefaultMemoryMinChanged(String),
    JavaDefaultMemoryMaxChanged(String),
    JavaDefaultJvmArgsChanged(String),
    SaveJavaDefaults,
    InstanceVersionChanged(String),
    VersionQueryChanged(String),
    SetVersionFilter(VersionFilter, bool),
    VersionSelected(String),
    ReloadVersionCatalog,
    VersionCatalogLoaded(GamePlatform, Result<Vec<game::VersionChoice>, String>),
    SearchMods,
    ModpackSearchChanged(String),
    SearchModpacks,
    PickLocalModpack,
    LocalModpackPicked(Option<PathBuf>),
    ModpacksSearched(Result<Vec<modpacks::ModpackProject>, String>),
    InstallModpack(String, String),
    ModpackInstallFinished(Result<GameInstance, String>),
    ResourcePackSearchChanged(String),
    SearchResourcePacks,
    SelectResourcePackTarget(String),
    OpenResourcePacks(String),
    ResourcePacksSearched(String, Result<Vec<resourcepacks::ResourcePackProject>, String>),
    InstallResourcePack(String),
    ResourcePackInstallFinished(String, Result<resourcepacks::InstalledResourcePack, String>),
    RemoveResourcePack(String, String),
    SelectModSource(ModSource),
    ModTargetSelected(String),
    OpenInstanceMods(String),
    OpenInstanceSettings(String),
    OpenInstanceDetails(String),
    PickInstanceAvatar(String),
    InstanceAvatarPicked(String, Option<PathBuf>),
    ResetInstanceAvatar(String),
    SaveInstanceSettings,
    InstanceMemoryMinChanged(String),
    InstanceMemoryMaxChanged(String),
    InstanceJavaPathChanged(String),
    PickInstanceJava,
    InstanceJavaPicked(Option<String>),
    InstanceJvmArgsChanged(String),
    InstanceGameArgsChanged(String),
    InstanceResolutionWidthChanged(String),
    InstanceResolutionHeightChanged(String),
    InstanceEnvironmentChanged(String),
    InstanceLoaderChanged(LoaderKind),
    RefreshInstanceContent,
    CreateWorld(String),
    DeleteInstanceWorld(String, String),
    DeleteInstanceScreenshot(String, String),
    OpenInstanceFolder(String, String),
    ServerNameChanged(String),
    ServerAddressChanged(String),
    AddServer,
    RemoveServer(String, usize),
    RemoveInstalledModFile(String, String),
    SetInstalledModEnabled(String, String, bool),
    LocalModFilesLoaded(String, Result<Vec<mods::InstalledModFile>, String>),
    InstalledModsFilterChanged(String),
    ShowMoreInstalledMods,
    ModsSearched(String, Result<Vec<mods::ModProject>, String>),
    InstalledModIconsLoaded(String, Result<Vec<mods::InstalledMod>, String>),
    InstallMod(String),
    ModInstallFinished(String, Result<Vec<mods::InstalledMod>, String>),
    RemoveMod(String, String),
    HorizonModsSearched(String, Result<Vec<horizon_mods::HorizonModProject>, String>),
    InstallHorizonMod(String),
    HorizonModInstallFinished(String, Result<Vec<horizon_mods::InstalledHorizonMod>, String>),
    RemoveHorizonMod(String, String),
    SetHorizonModEnabled(String, String, bool),
    CreateInstance,
    OpenCreateInstance,
    CloseCreateInstance,
    SelectInstance(String),
    LaunchInstance(String),
    LaunchFinished(String, Result<LaunchOutcome, String>),
    DeleteInstance(String),
    OfflineNameChanged(String),
    AddOfflineAccount,
    SelectAccount(String),
    DeleteAccount(String),
    SelectWardrobeAccount(String),
    CapeNameChanged(String),
    PickCapeFile,
    CapeFilePicked {
        account_id: String,
        account_uuid: String,
        requested_name: String,
        result: Result<Option<(String, Vec<u8>)>, String>,
    },
    CapeImportFinished {
        account_id: String,
        account_uuid: String,
        name: String,
        result: Result<capes::CapeCollection, String>,
    },
    SelectCape(String),
    ActivateCape(String),
    DeleteCape(String),
    CopyCapeSourcePath,
    SelectCapeGameInstance(String),
    InstallCapeGameMod,
    CapeGameModInstallFinished(String, Result<Vec<mods::InstalledMod>, String>),
    SkinNameChanged(String),
    RenameNameChanged(String),
    SkinModelChanged(store::SkinModel),
    PickSkinFile,
    SkinFilePicked {
        account_uuid: String,
        requested_name: String,
        model: store::SkinModel,
        result: Result<Option<(String, Vec<u8>)>, String>,
    },
    SelectSkin(String),
    ActivateSkin(String),
    RenameSelectedSkin,
    SetSkinModel(String, store::SkinModel),
    DeleteSkin(String),
    ApplySkin(String),
    SkinApplied(String, String, Result<(), String>),
    MicrosoftSkinLoaded(String, Result<Option<(Vec<u8>, store::SkinModel)>, String>),
    RotateSkinPreview(f32),
    MicrosoftClientIdChanged(String),
    SaveMicrosoftClientId,
    StartMicrosoftLogin,
    BrowserLoginFinished(Result<auth::BrowserLoginResult, String>),
    DeviceCodeReady(Result<DeviceCodePrompt, String>),
    OpenMicrosoftVerification,
    PollMicrosoftLogin,
    MicrosoftPollFinished(Result<PollResult, String>),
    ToggleFavorite(String),
    OpenNews(usize),
    RefreshRecentPlays,
    RefreshLaunchLog,
    OpenLaunchConsole,
    CloseLaunchConsole,
    CopyLaunchLog,
    CopyLaunchError,
    PickBackground,
    BackgroundPicked(Result<Option<String>, String>),
    ResetBackground,
    SetBackgroundPreset(String),
    ToggleTelemetry(bool),
    SetLanguage(String),
    ToggleDiscordRpc(bool),
    RetryDiscordRpc,
    DiscordRpcUpdated(Result<String, String>),
    ToggleUpdateNotes(bool),
    ToggleAnimations(bool),
    ToggleHoverSounds(bool),
    ToggleMinimizeToTray(bool),
    ToggleInstanceMinimizeToTray(bool),
    CheckDiscordDiagnostics,
    DiscordDiagnosticsLoaded(String),
    OpenDiscordDeveloperPortal,
    HoverButton,
    PollTray,
    RestoreFromTray,
    CheckUpdates,
    UpdatesLoaded(Result<Vec<UpdateEntry>, String>),
    OpenGithubReleases,
    OpenUpdate(String),
    WardrobeAnimationTick,
    UiAnimationTick,
    OpenRepository,
    Info(&'static str),
}

#[derive(Debug)]
pub struct App {
    page: Page,
    platform: PlatformChoice,
    client: ClientDistribution,
    loader: LoaderKind,
    search: String,
    notice: Option<String>,
    social_server_input: String,
    social_profile_id: Option<String>,
    social_search_query: String,
    social_search_results: Vec<social::SocialUser>,
    social_client: Option<social::SocialClient>,
    social_user: Option<social::SocialUser>,
    social_friends: Vec<social::SocialFriend>,
    social_requests: Vec<social::SocialFriendRequest>,
    social_invites: Vec<social::SocialInvite>,
    social_status: String,
    social_visibility: String,
    social_busy: bool,
    art: image::Handle,
    data: PersistedState,
    instance_name: String,
    instance_description: String,
    instance_version: String,
    create_memory_min: String,
    create_memory_max: String,
    create_java_path: String,
    version_query: String,
    show_release_versions: bool,
    show_snapshot_versions: bool,
    show_beta_versions: bool,
    show_alpha_versions: bool,
    version_choices: Vec<game::VersionChoice>,
    version_platform: Option<GamePlatform>,
    versions_busy: bool,
    versions_error: Option<String>,
    mod_target_instance: Option<String>,
    mod_results: Vec<mods::ModProject>,
    installed_mods: Vec<mods::InstalledMod>,
    horizon_mod_results: Vec<horizon_mods::HorizonModProject>,
    horizon_installed_mods: Vec<horizon_mods::InstalledHorizonMod>,
    mod_source: ModSource,
    mods_busy: bool,
    mods_busy_project: Option<String>,
    mods_error: Option<String>,
    modpack_search: String,
    modpack_results: Vec<modpacks::ModpackProject>,
    modpacks_busy: bool,
    modpack_installing: Option<String>,
    resourcepack_target_instance: Option<String>,
    resourcepack_search: String,
    resourcepack_results: Vec<resourcepacks::ResourcePackProject>,
    resourcepack_installed: Vec<resourcepacks::InstalledResourcePack>,
    resourcepacks_busy: bool,
    resourcepacks_busy_project: Option<String>,
    resourcepacks_error: Option<String>,
    offline_name: String,
    client_id: String,
    device_code: Option<DeviceCodePrompt>,
    auth_busy: bool,
    launch_busy: Option<String>,
    wardrobe_account_id: Option<String>,
    wardrobe_skins: Vec<store::SkinEntry>,
    wardrobe_active_skin_id: Option<String>,
    wardrobe_selected_skin_id: Option<String>,
    skin_name: String,
    rename_skin_name: String,
    skin_model: store::SkinModel,
    show_instance_creator: bool,
    wardrobe_preview: Option<std::sync::Arc<Vec<[u8; 4]>>>,
    wardrobe_skin_previews: HashMap<String, std::sync::Arc<Vec<[u8; 4]>>>,
    wardrobe_angle: f32,
    wardrobe_walk_phase: f32,
    capes_entries: Vec<capes::CapeEntry>,
    capes_active_id: Option<String>,
    capes_selected_id: Option<String>,
    cape_name: String,
    cape_preview_frames: Vec<capes::CapeFrame>,
    cape_preview_frame_index: usize,
    cape_preview_angle: f32,
    cape_mod_installing: bool,
    recent_plays: Vec<store::RecentPlay>,
    selected_news: Option<usize>,
    background: Option<image::Handle>,
    background_presets: Vec<PathBuf>,
    launch_log: game::LaunchLog,
    launch_output: Vec<String>,
    launch_console_open: bool,
    launch_status: String,
    launch_error: Option<String>,
    updates: Vec<UpdateEntry>,
    updates_busy: bool,
    updates_error: Option<String>,
    discord_rpc_status: String,
    instance_settings_id: Option<String>,
    instance_settings: store::InstanceSettings,
    instance_settings_loader: LoaderKind,
    instance_worlds: Vec<store::LocalFileEntry>,
    instance_screenshots: Vec<store::LocalFileEntry>,
    instance_servers: Vec<crate::instance_tools::ServerEntry>,
    server_name_input: String,
    server_address_input: String,
    local_mod_files: Vec<mods::InstalledModFile>,
    mod_icon_handles: HashMap<String, image::Handle>,
    installed_mod_filter: String,
    installed_mods_visible: usize,
    update_available: bool,
    tray_active: bool,
    discord_diagnostics: String,
    animation_phase: f32,
    page_transition_alpha: f32,
}

fn background_presets_dir() -> PathBuf {
    if let Ok(executable) = std::env::current_exe() {
        if let Some(parent) = executable.parent() {
            let bundled = parent.join("assets").join("backgrounds");
            if bundled.is_dir() {
                return bundled;
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("backgrounds")
}

fn load_background_presets() -> Vec<PathBuf> {
    let directory = background_presets_dir();
    std::fs::read_dir(directory)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path.extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| {
                        matches!(extension.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp")
                    })
        })
        .collect()
}

impl Default for App {
    fn default() -> Self {
        let data = store::load();
        let background = data.settings.background_image.as_ref()
            .filter(|path| std::path::Path::new(path).is_file())
            .map(image::Handle::from_path);
        let background_presets = load_background_presets();
        let wardrobe_account_id = data.settings.selected_account_id.as_ref()
            .and_then(|id| data.accounts.iter().find(|account| &account.id == id))
            .map(|account| account.id.clone())
            .or_else(|| data.accounts.first().map(|account| account.id.clone()));
        let wardrobe_collection = wardrobe_account_id.as_ref()
            .and_then(|id| data.accounts.iter().find(|account| &account.id == id))
            .and_then(|account| store::load_skin_collection(&account.uuid).ok())
            .unwrap_or_default();
        let wardrobe_selected_skin_id = wardrobe_collection.active_skin_id.clone()
            .or_else(|| wardrobe_collection.skins.first().map(|skin| skin.id.clone()));
        let cape_collection = wardrobe_account_id.as_ref()
            .and_then(|id| data.accounts.iter().find(|account| &account.id == id))
            .and_then(|account| capes::load_collection(&account.uuid).ok())
            .unwrap_or_default();
        let capes_selected_id = cape_collection.active_cape_id.clone()
            .or_else(|| cape_collection.capes.first().map(|cape| cape.id.clone()));
        let wardrobe_skin_previews = wardrobe_account_id.as_ref()
            .and_then(|id| data.accounts.iter().find(|account| &account.id == id))
            .map(|account| {
                wardrobe_collection.skins.iter()
                    .filter_map(|skin| store::load_skin_pixels(&account.uuid, &skin.id)
                        .ok()
                        .map(|texture| (skin.id.clone(), texture)))
                    .collect::<HashMap<_, _>>()
            })
            .unwrap_or_default();
        Self {
            page: Page::Home,
            platform: PlatformChoice::Java,
            client: ClientDistribution::Vanilla,
            loader: LoaderKind::Vanilla,
            search: String::new(),
            notice: None,
            social_server_input: data.settings.social_server_url.clone(),
            social_profile_id: None,
            social_search_query: String::new(),
            social_search_results: Vec::new(),
            social_client: None,
            social_user: None,
            social_friends: Vec::new(),
            social_requests: Vec::new(),
            social_invites: Vec::new(),
            social_status: data.settings.social_presence_status.clone(),
            social_visibility: data.settings.social_presence_visibility.clone(),
            social_busy: false,
            art: image::Handle::from_bytes(&include_bytes!("../assets/hero.jpg")[..]),
            instance_name: String::new(),
            instance_description: String::new(),
            instance_version: "stable".to_owned(),
            create_memory_min: data.settings.java_default_memory_min.clone(),
            create_memory_max: data.settings.java_default_memory_max.clone(),
            create_java_path: if data.settings.java_runtime_source == store::JavaRuntimeSource::Custom {
                data.settings.java_default_path.clone()
            } else {
                String::new()
            },
            version_query: String::new(),
            show_release_versions: true,
            show_snapshot_versions: true,
            show_beta_versions: false,
            show_alpha_versions: false,
            version_choices: Vec::new(),
            version_platform: None,
            versions_busy: false,
            versions_error: None,
            mod_target_instance: None,
            mod_results: Vec::new(),
            installed_mods: Vec::new(),
            horizon_mod_results: Vec::new(),
            horizon_installed_mods: Vec::new(),
            mod_source: ModSource::Modrinth,
            mods_busy: false,
            mods_busy_project: None,
            mods_error: None,
            modpack_search: String::new(),
            modpack_results: Vec::new(),
            modpacks_busy: false,
            modpack_installing: None,
            resourcepack_target_instance: data.settings.selected_instance_id.clone()
                .filter(|id| data.instances.iter().any(|item| item.id.0 == *id && item.platform == GamePlatform::Java))
                .or_else(|| data.instances.iter().find(|item| item.platform == GamePlatform::Java).map(|item| item.id.0.clone())),
            resourcepack_search: String::new(),
            resourcepack_results: Vec::new(),
            resourcepack_installed: Vec::new(),
            resourcepacks_busy: false,
            resourcepacks_busy_project: None,
            resourcepacks_error: None,
            offline_name: String::new(),
            client_id: data.settings.microsoft_client_id.clone(),
            device_code: None,
            auth_busy: false,
            launch_busy: None,
            wardrobe_account_id,
            wardrobe_skins: wardrobe_collection.skins,
            wardrobe_active_skin_id: wardrobe_collection.active_skin_id,
            wardrobe_selected_skin_id: wardrobe_selected_skin_id.clone(),
            skin_name: String::new(),
            rename_skin_name: String::new(),
            skin_model: store::SkinModel::Classic,
            show_instance_creator: false,
            wardrobe_preview: wardrobe_selected_skin_id.as_ref()
                .and_then(|id| wardrobe_skin_previews.get(id).cloned()),
            wardrobe_skin_previews,
            wardrobe_angle: 0.0,
            wardrobe_walk_phase: 0.0,
            capes_entries: cape_collection.capes,
            capes_active_id: cape_collection.active_cape_id,
            capes_selected_id,
            cape_name: String::new(),
            cape_preview_frames: Vec::new(),
            cape_preview_frame_index: 0,
            cape_preview_angle: std::f32::consts::PI - 0.58,
            cape_mod_installing: false,
            recent_plays: store::load_recent_plays(),
            selected_news: None,
            background,
            background_presets,
            launch_log: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            launch_output: Vec::new(),
            launch_console_open: false,
            launch_status: "Ожидание запуска".to_owned(),
            launch_error: None,
            updates: Vec::new(),
            updates_busy: false,
            updates_error: None,
            discord_rpc_status: if data.settings.discord_rpc_enabled {
                "Включён в настройках".to_owned()
            } else {
                "Выключен".to_owned()
            },
            instance_settings_id: None,
            instance_settings: store::InstanceSettings::default(),
            instance_settings_loader: LoaderKind::Vanilla,
            instance_worlds: Vec::new(),
            instance_screenshots: Vec::new(),
            instance_servers: Vec::new(),
            server_name_input: String::new(),
            server_address_input: String::new(),
            local_mod_files: Vec::new(),
            mod_icon_handles: HashMap::new(),
            installed_mod_filter: String::new(),
            installed_mods_visible: 24,
            update_available: false,
            tray_active: false,
            discord_diagnostics: crate::discord::diagnostics(),
            animation_phase: 0.0,
            page_transition_alpha: 0.0,
            data,
        }
    }
}


fn supports_mod_catalog(instance: &GameInstance) -> bool {
    match instance.platform {
        GamePlatform::Java => !matches!(instance.loader, LoaderKind::Vanilla),
        GamePlatform::Horizon | GamePlatform::HorizonOffline => true,
    }
}

fn start_catalog_search(app: &mut App, instance: GameInstance) -> iced::Task<Message> {
    let target_id = instance.id.0.clone();
    app.mod_target_instance = Some(target_id.clone());
    app.mods_busy = true;
    app.mods_busy_project = None;
    app.mods_error = None;
    app.mod_results.clear();
    app.horizon_mod_results.clear();

    match instance.platform {
        GamePlatform::Java => {
            app.local_mod_files.clear();
            app.installed_mods_visible = 24;
            app.mod_source = ModSource::Modrinth;
            app.horizon_installed_mods.clear();
            app.installed_mods = mods::installed(&target_id).unwrap_or_default();
            let file_target = target_id.clone();
            let search_target = target_id.clone();
            iced::Task::batch(vec![
                iced::Task::perform(
                    mods::local_files_async(file_target.clone()),
                    move |result| Message::LocalModFilesLoaded(file_target, result),
                ),
                iced::Task::perform(
                    mods::search(instance, app.search.clone()),
                    move |result| Message::ModsSearched(search_target, result),
                ),
            ])
        }
        GamePlatform::Horizon | GamePlatform::HorizonOffline => {
            app.mod_source = ModSource::Horizon;
            app.installed_mods.clear();
            app.horizon_installed_mods = horizon_mods::installed(&target_id).unwrap_or_default();
            iced::Task::perform(
                horizon_mods::search(instance, app.search.clone()),
                move |result| Message::HorizonModsSearched(target_id, result),
            )
        }
    }
}

fn start_resourcepack_search(app: &mut App, instance: GameInstance) -> iced::Task<Message> {
    let target_id = instance.id.0.clone();
    app.resourcepack_target_instance = Some(target_id.clone());
    app.resourcepack_installed = resourcepacks::installed(&target_id).unwrap_or_default();
    app.resourcepack_results.clear();
    app.resourcepacks_busy = true;
    app.resourcepacks_error = None;
    app.resourcepacks_busy_project = None;
    iced::Task::perform(
        resourcepacks::search(instance, app.resourcepack_search.clone()),
        move |result| Message::ResourcePacksSearched(target_id, result),
    )
}

fn discord_presence_task(
    enabled: bool,
    details: String,
    state: String,
) -> iced::Task<Message> {
    let application_id = crate::discord::application_id().to_owned();
    iced::Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                crate::discord::set_presence(enabled, &application_id, &details, &state)
            })
            .await
            .map_err(|error| format!("Задача Discord RPC завершилась с ошибкой: {error}"))?
        },
        Message::DiscordRpcUpdated,
    )
}

fn discord_rpc_task(enabled: bool) -> iced::Task<Message> {
    discord_presence_task(
        enabled,
        "GlowstoneCL".to_owned(),
        "Выбирает сборку Minecraft".to_owned(),
    )
}

/// Reconnects Discord Rich Presence after application startup when the user left it enabled.
pub fn initial_task(app: &App) -> iced::Task<Message> {
    let mut tasks = vec![
        iced::Task::perform(updates::fetch_recent_changes(), Message::UpdatesLoaded),
    ];
    let server = app.data.settings.social_server_url.trim().to_owned();
    if !server.is_empty() {
        if let Some(profile) = app.data.settings.selected_account_id.as_deref()
            .and_then(|id| app.data.accounts.iter().find(|account| account.id == id))
            .cloned()
        {
            let profile_id = profile.id.clone();
            tasks.push(iced::Task::perform(
                async move { social::SocialClient::connect_profile(&server, &profile).await },
                move |result| Message::SocialAuthFinished(profile_id, result),
            ));
        }
    }
    if app.data.settings.discord_rpc_enabled && !crate::discord::application_id().is_empty() {
        tasks.push(discord_rpc_task(true));
    }
    iced::Task::batch(tasks)
}

pub fn update(app: &mut App, message: Message) -> iced::Task<Message> {
    match message {
        Message::Navigate(page) => {
            if app.data.settings.animations_enabled && app.page != page {
                app.page_transition_alpha = 0.30;
            }
            app.page = page;
            if page == Page::Social {
                app.notice = None;
                let selected_id = app.data.settings.selected_account_id.clone();
                if app.social_client.is_some() && app.social_profile_id == selected_id {
                    let dashboard_client = app.social_client.clone().expect("checked above");
                    app.social_busy = true;
                    return iced::Task::perform(
                        async move { dashboard_client.dashboard().await },
                        Message::SocialDashboardLoaded,
                    );
                }
                return social_connect_task(app);
            }
            if page == Page::Modpacks && app.modpack_results.is_empty() && !app.modpacks_busy {
                app.modpacks_busy = true;
                return iced::Task::perform(
                    modpacks::search(app.modpack_search.clone()),
                    Message::ModpacksSearched,
                );
            }
            if page == Page::ResourcePacks {
                let selected = app.resourcepack_target_instance.as_deref()
                    .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id && item.platform == GamePlatform::Java))
                    .cloned()
                    .or_else(|| app.data.settings.selected_instance_id.as_deref()
                        .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id && item.platform == GamePlatform::Java))
                        .cloned())
                    .or_else(|| app.data.instances.iter().find(|item| item.platform == GamePlatform::Java).cloned());
                if let Some(instance) = selected {
                    return start_resourcepack_search(app, instance);
                }
                app.resourcepack_target_instance = None;
                app.resourcepacks_busy = false;
                app.resourcepacks_error = Some("Сначала создай сборку Minecraft Java, чтобы устанавливать ресурс-паки.".to_owned());
            }
            if page == Page::News {
                app.selected_news = None;
                if !app.updates_busy {
                    app.updates_busy = true;
                    app.updates_error = None;
                    return iced::Task::perform(updates::fetch_recent_changes(), Message::UpdatesLoaded);
                }
            }
            app.notice = None;
            if page == Page::Wardrobe {
                ensure_wardrobe_account(app);
                refresh_wardrobe(app);
                if let Some(account) = wardrobe_account(app)
                    .filter(|account| account.kind == AccountKind::Microsoft)
                    .cloned()
                {
                    let uuid = account.uuid.clone();
                    return iced::Task::perform(
                        game::fetch_microsoft_skin(account, app.client_id.clone()),
                        move |result| Message::MicrosoftSkinLoaded(uuid, result),
                    );
                }
            }
            if page == Page::Capes {
                ensure_wardrobe_account(app);
                refresh_wardrobe(app);
                refresh_capes(app);
                let cape_target_valid = app.mod_target_instance.as_ref().is_some_and(|id| {
                    app.data.instances.iter().any(|instance| {
                        instance.id.0 == *id
                            && instance.platform == GamePlatform::Java
                            && !matches!(instance.loader, LoaderKind::Vanilla)
                    })
                });
                if !cape_target_valid {
                    app.mod_target_instance = app.data.instances.iter()
                        .rev()
                        .find(|instance| {
                            instance.platform == GamePlatform::Java
                                && !matches!(instance.loader, LoaderKind::Vanilla)
                        })
                        .map(|instance| instance.id.0.clone());
                }
            }
            if page == Page::Instances && app.version_platform != Some(app.platform.into()) {
                let platform = app.platform.into();
                app.versions_busy = true;
                app.versions_error = None;
                return iced::Task::perform(
                    game::available_versions(platform),
                    move |result| Message::VersionCatalogLoaded(platform, result),
                );
            }
            if page == Page::Catalog {
                let selected = app.data.settings.selected_instance_id.as_deref()
                    .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id))
                    .filter(|item| supports_mod_catalog(item))
                    .cloned()
                    .or_else(|| app.data.instances.iter().find(|item| supports_mod_catalog(item)).cloned());
                if let Some(instance) = selected {
                    return start_catalog_search(app, instance);
                }
                app.mod_target_instance = None;
                app.mods_busy = false;
                app.mods_error = Some("Сначала создай Java-сборку с мод-загрузчиком или Horizon-сборку.".to_owned());
            }
        }
        Message::SelectPlatform(platform) => {
            app.platform = platform;
            if platform != PlatformChoice::Java {
                app.client = ClientDistribution::Vanilla;
            }
            app.loader = match platform {
                PlatformChoice::Java => LoaderKind::Vanilla,
                PlatformChoice::Horizon | PlatformChoice::HorizonOffline => LoaderKind::HorizonContent,
            };
            app.instance_version = "stable".to_owned();
            app.version_query.clear();
            app.version_choices.clear();
            app.version_platform = None;
            app.versions_busy = true;
            app.versions_error = None;
            app.notice = None;
            let game_platform = platform.into();
            return iced::Task::perform(
                game::available_versions(game_platform),
                move |result| Message::VersionCatalogLoaded(game_platform, result),
            );
        }
        Message::SelectClient(client) => {
            if client.is_valid_for(app.platform.into()) {
                app.client = client;
                if client == ClientDistribution::Glowstone && app.platform == PlatformChoice::Java {
                    // The first published adapter is deliberately pinned to this exact
                    // Minecraft/Fabric combination so a new Glowstone profile is testable.
                    app.loader = LoaderKind::Fabric;
                    app.instance_version = "1.21.1".to_owned();
                    app.version_query.clear();
                }
            }
        }
        Message::SelectLoader(loader) => {
            if loader.is_valid_for(app.platform.into())
                && (app.client != ClientDistribution::Glowstone || loader == LoaderKind::Fabric)
            {
                app.loader = loader;
            }
        }
        Message::SearchChanged(value) => {
            app.search = value;
            app.page = Page::Catalog;
            app.notice = None;
            if app.mod_target_instance.is_none() {
                let selected = app.data.settings.selected_instance_id.as_deref()
                    .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id))
                    .filter(|item| supports_mod_catalog(item))
                    .cloned()
                    .or_else(|| app.data.instances.iter().find(|item| supports_mod_catalog(item)).cloned());
                if let Some(instance) = selected {
                    app.mod_target_instance = Some(instance.id.0.clone());
                    match instance.platform {
                        GamePlatform::Java => {
                            app.mod_source = ModSource::Modrinth;
                            app.installed_mods = mods::installed(&instance.id.0).unwrap_or_default();
                            app.horizon_installed_mods.clear();
                        }
                        GamePlatform::Horizon | GamePlatform::HorizonOffline => {
                            app.mod_source = ModSource::Horizon;
                            app.horizon_installed_mods = horizon_mods::installed(&instance.id.0).unwrap_or_default();
                            app.installed_mods.clear();
                        }
                    }
                }
            }
        }
        Message::ModpackSearchChanged(value) => app.modpack_search = value,
        Message::ResourcePackSearchChanged(value) => app.resourcepack_search = value,
        Message::SearchResourcePacks => {
            let Some(target_id) = app.resourcepack_target_instance.clone() else {
                app.resourcepacks_error = Some("Сначала выбери сборку Java.".to_owned());
                return iced::Task::none();
            };
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == target_id && item.platform == GamePlatform::Java)
                .cloned()
            else {
                app.resourcepacks_error = Some("Выбранная сборка не найдена или не является Java.".to_owned());
                return iced::Task::none();
            };
            return start_resourcepack_search(app, instance);
        }
        Message::SelectResourcePackTarget(target_id) => {
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == target_id && item.platform == GamePlatform::Java)
                .cloned()
            else {
                app.resourcepacks_error = Some("Ресурс-паки доступны только для сборок Minecraft Java.".to_owned());
                return iced::Task::none();
            };
            return start_resourcepack_search(app, instance);
        }
        Message::OpenResourcePacks(instance_id) => {
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == instance_id && item.platform == GamePlatform::Java)
                .cloned()
            else {
                app.notice = Some("Ресурс-паки Modrinth доступны только для Minecraft Java.".to_owned());
                return iced::Task::none();
            };
            app.page = Page::ResourcePacks;
            app.notice = None;
            return start_resourcepack_search(app, instance);
        }
        Message::ResourcePacksSearched(target_id, result) => {
            if app.resourcepack_target_instance.as_deref() == Some(target_id.as_str()) {
                app.resourcepacks_busy = false;
                match result {
                    Ok(results) => {
                        app.resourcepack_results = results;
                        app.resourcepacks_error = None;
                    }
                    Err(error) => {
                        app.resourcepack_results.clear();
                        app.resourcepacks_error = Some(error);
                    }
                }
            }
        }
        Message::InstallResourcePack(project_id) => {
            if app.resourcepacks_busy_project.is_some() {
                app.notice = Some("Дождись завершения текущей загрузки ресурс-пака.".to_owned());
                return iced::Task::none();
            }
            let Some(target_id) = app.resourcepack_target_instance.clone() else {
                app.notice = Some("Сначала выбери сборку Java.".to_owned());
                return iced::Task::none();
            };
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == target_id && item.platform == GamePlatform::Java)
                .cloned()
            else {
                app.notice = Some("Выбранная сборка не найдена.".to_owned());
                return iced::Task::none();
            };
            let project_name = app.resourcepack_results.iter()
                .find(|item| item.project_id == project_id)
                .map(|item| item.title.clone())
                .unwrap_or_else(|| "Resource Pack".to_owned());
            app.resourcepacks_busy_project = Some(project_id.clone());
            app.notice = Some(format!("Скачиваю ресурс-пак {project_name} и проверяю SHA-1/SHA-512…"));
            return iced::Task::perform(
                resourcepacks::install(instance, project_id, project_name),
                move |result| Message::ResourcePackInstallFinished(target_id, result),
            );
        }
        Message::ResourcePackInstallFinished(target_id, result) => {
            if app.resourcepack_target_instance.as_deref() == Some(target_id.as_str()) {
                app.resourcepacks_busy_project = None;
                app.resourcepack_installed = resourcepacks::installed(&target_id).unwrap_or_default();
                match result {
                    Ok(pack) => app.notice = Some(format!(
                        "Ресурс-пак «{}» установлен. Перезапусти Minecraft или обнови ресурс-паки в настройках игры.",
                        pack.title
                    )),
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::RemoveResourcePack(instance_id, file_name) => {
            match resourcepacks::remove(&instance_id, &file_name) {
                Ok(()) => {
                    app.resourcepack_installed = resourcepacks::installed(&instance_id).unwrap_or_default();
                    app.notice = Some(format!("Ресурс-пак {file_name} удалён из этой сборки."));
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::PickLocalModpack => {
            app.show_instance_creator = false;
            if app.modpacks_busy {
                app.notice = Some("Дождись завершения текущей операции с модпаками.".to_owned());
                return iced::Task::none();
            }
            return iced::Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Импортировать модпак Modrinth")
                        .add_filter("Modrinth modpack (.mrpack)", &["mrpack"])
                        .pick_file()
                        .await
                        .map(|file| file.path().to_path_buf())
                },
                Message::LocalModpackPicked,
            );
        }
        Message::LocalModpackPicked(path) => {
            let Some(path) = path else {
                return iced::Task::none();
            };
            if app.modpacks_busy {
                app.notice = Some("Дождись завершения текущей операции с модпаками.".to_owned());
                return iced::Task::none();
            }
            let file_name = path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "modpack.mrpack".to_owned());
            app.modpacks_busy = true;
            app.modpack_installing = None;
            app.notice = Some(format!("Импортирую локальный модпак {file_name}…"));
            return iced::Task::perform(
                modpacks::install_file(path),
                Message::ModpackInstallFinished,
            );
        }
        Message::SearchModpacks => {
            app.modpacks_busy = true;
            return iced::Task::perform(
                modpacks::search(app.modpack_search.clone()),
                Message::ModpacksSearched,
            );
        }
        Message::ModpacksSearched(result) => {
            app.modpacks_busy = false;
            match result {
                Ok(results) => {
                    app.modpack_results = results;
                    app.mods_error = None;
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::InstallModpack(project_id, project_name) => {
            if app.modpacks_busy {
                app.notice = Some("Дождись завершения текущей операции с модпаками.".to_owned());
                return iced::Task::none();
            }
            app.modpacks_busy = true;
            app.modpack_installing = Some(project_id.clone());
            app.notice = Some(format!("Устанавливаю модпак {project_name} в отдельную сборку…"));
            return iced::Task::perform(
                modpacks::install_project(project_id, project_name),
                Message::ModpackInstallFinished,
            );
        }
        Message::ModpackInstallFinished(result) => {
            app.modpacks_busy = false;
            app.modpack_installing = None;
            match result {
                Ok(instance) => {
                    let id = instance.id.0.clone();
                    app.data.instances.retain(|existing| existing.id.0 != id);
                    app.data.instances.push(instance);
                    app.data.settings.selected_instance_id = Some(id.clone());
                    app.platform = PlatformChoice::Java;
                    app.client = app.data.instances.last().map(|instance| instance.client).unwrap_or(ClientDistribution::Vanilla);
                    app.loader = app.data.instances.last().map(|instance| instance.loader).unwrap_or(LoaderKind::Vanilla);
                    app.page = Page::Instances;
                    app.notice = store::save(&app.data)
                        .err()
                        .map(|error| format!("Модпак установлен, но не удалось сохранить профиль: {error}"))
                        .or_else(|| Some("Модпак установлен в отдельную сборку. При первом запуске загрузятся ресурсы Minecraft и Java.".to_owned()));
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SearchMods => {
            let Some(target_id) = app.mod_target_instance.clone() else {
                app.mods_error = Some("Сначала выбери сборку с поддержкой модов.".to_owned());
                return iced::Task::none();
            };
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == target_id && supports_mod_catalog(item))
                .cloned()
            else {
                app.mods_error = Some("Выбранная сборка не поддерживает установку модов.".to_owned());
                return iced::Task::none();
            };
            app.mods_error = None;
            return start_catalog_search(app, instance);
        }
        Message::SelectModSource(source) => {
            app.mod_source = source;
            let selected = app.mod_target_instance.as_deref()
                .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id))
                .filter(|item| match source {
                    ModSource::Horizon => matches!(item.platform, GamePlatform::Horizon | GamePlatform::HorizonOffline),
                    ModSource::Modrinth => item.platform == GamePlatform::Java && !matches!(item.loader, LoaderKind::Vanilla),
                })
                .cloned()
                .or_else(|| app.data.instances.iter().find(|item| match source {
                    ModSource::Horizon => matches!(item.platform, GamePlatform::Horizon | GamePlatform::HorizonOffline),
                    ModSource::Modrinth => item.platform == GamePlatform::Java && !matches!(item.loader, LoaderKind::Vanilla),
                }).cloned());
            let Some(instance) = selected else {
                app.mod_target_instance = None;
                app.mods_error = Some(match source {
                    ModSource::Horizon => "Создай Horizon-сборку, чтобы просматривать HMOD.".to_owned(),
                    ModSource::Modrinth => "Создай Java-сборку с Fabric, Forge, NeoForge или Quilt.".to_owned(),
                });
                return iced::Task::none();
            };
            app.mod_target_instance = Some(instance.id.0.clone());
            return start_catalog_search(app, instance);
        }
        Message::ModTargetSelected(target_id) => {
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == target_id && supports_mod_catalog(item))
                .cloned()
            else {
                app.mods_error = Some("Vanilla не поддерживает установку модов. Выбери Java-сборку с загрузчиком или Horizon.".to_owned());
                return iced::Task::none();
            };
            return start_catalog_search(app, instance);
        }
        Message::OpenInstanceSettings(instance_id) => {
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == instance_id).cloned()
            else {
                app.notice = Some("Сборка не найдена.".to_owned());
                return iced::Task::none();
            };
            app.instance_settings_id = Some(instance_id.clone());
            app.instance_settings = match store::load_instance_settings(&instance_id) {
                Ok(settings) => settings,
                Err(error) => {
                    app.notice = Some(error);
                    store::InstanceSettings::default()
                }
            };
            app.instance_settings_loader = instance.loader;
            app.data.settings.selected_instance_id = Some(instance_id.clone());
            app.instance_worlds = store::list_instance_folder(&instance_id, "saves").unwrap_or_default();
            app.instance_screenshots = store::list_instance_folder(&instance_id, "screenshots").unwrap_or_default();
            app.instance_servers = match crate::instance_tools::list_servers(&instance_id) {
                Ok(servers) => servers,
                Err(error) => {
                    app.notice = Some(error);
                    Vec::new()
                }
            };
            app.local_mod_files.clear();
            app.server_name_input.clear();
            app.server_address_input.clear();
            if app.data.settings.animations_enabled {
                app.page_transition_alpha = 0.30;
            }
            app.page = Page::InstanceSettings;
            let _ = store::save(&app.data);
            if instance.platform == GamePlatform::Java {
                return iced::Task::perform(
                    mods::local_files_async(instance_id.clone()),
                    move |result| Message::LocalModFilesLoaded(instance_id, result),
                );
            } else {
                app.horizon_installed_mods = horizon_mods::installed(&instance_id).unwrap_or_default();
            }
        }
        Message::OpenInstanceDetails(instance_id) => {
            if app.data.instances.iter().any(|item| item.id.0 == instance_id) {
                app.data.settings.selected_instance_id = Some(instance_id);
                app.page = Page::InstanceDetails;
                app.notice = store::save(&app.data).err()
                    .map(|error| format!("Не удалось сохранить выбранную сборку: {error}"));
            }
        }
        Message::PickInstanceAvatar(instance_id) => {
            return iced::Task::perform(
                async move {
                    rfd::AsyncFileDialog::new()
                        .set_title("Выберите изображение аватара сборки")
                        .add_filter("Изображения", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                        .await
                        .map(|file| file.path().to_path_buf())
                },
                move |path| Message::InstanceAvatarPicked(instance_id, path),
            );
        }
        Message::InstanceAvatarPicked(instance_id, source) => {
            if let Some(source) = source {
                let result = (|| -> Result<(), String> {
                    let metadata = std::fs::symlink_metadata(&source)
                        .map_err(|error| format!("Не удалось открыть изображение: {error}"))?;
                    if metadata.file_type().is_symlink() || !metadata.is_file() || metadata.len() > 8 * 1024 * 1024 {
                        return Err("Аватар должен быть обычным файлом изображения размером не более 8 MiB.".to_owned());
                    }
                    let extension = source.extension().and_then(|value| value.to_str())
                        .map(str::to_ascii_lowercase)
                        .filter(|value| matches!(value.as_str(), "png" | "jpg" | "jpeg" | "webp"))
                        .ok_or_else(|| "Поддерживаются только PNG, JPG и WebP.".to_owned())?;
                    let signature = std::fs::read(&source)
                        .map_err(|error| format!("Не удалось прочитать изображение: {error}"))?;
                    let valid_image = match extension.as_str() {
                        "png" => signature.starts_with(b"\\x89PNG\\r\\n\\x1a\\n"),
                        "jpg" | "jpeg" => signature.starts_with(&[0xff, 0xd8, 0xff]),
                        "webp" => signature.len() >= 12
                            && &signature[..4] == b"RIFF"
                            && &signature[8..12] == b"WEBP",
                        _ => false,
                    };
                    if !valid_image {
                        return Err("Содержимое файла не совпадает с форматом изображения.".to_owned());
                    }
                    let directory = store::instance_directory(&instance_id)?;
                    std::fs::create_dir_all(&directory)
                        .map_err(|error| format!("Не удалось открыть папку сборки: {error}"))?;
                    let temporary = directory.join(format!(".avatar-upload.{extension}.tmp"));
                    let target = directory.join(format!("avatar.{extension}"));
                    std::fs::copy(&source, &temporary)
                        .map_err(|error| format!("Не удалось скопировать аватар: {error}"))?;
                    for old_extension in ["png", "jpg", "jpeg", "webp"] {
                        let old = directory.join(format!("avatar.{old_extension}"));
                        if old != target && old.is_file() {
                            let _ = std::fs::remove_file(old);
                        }
                    }
                    if target.exists() {
                        std::fs::remove_file(&target)
                            .map_err(|error| format!("Не удалось заменить старый аватар: {error}"))?;
                    }
                    std::fs::rename(&temporary, &target)
                        .map_err(|error| format!("Не удалось сохранить аватар сборки: {error}"))?;
                    Ok(())
                })();
                app.notice = Some(match result {
                    Ok(()) => "Аватар сборки обновлён.".to_owned(),
                    Err(error) => error,
                });
            }
        }
        Message::ResetInstanceAvatar(instance_id) => {
            match store::instance_directory(&instance_id) {
                Ok(directory) => {
                    let mut failed = None;
                    for extension in ["png", "jpg", "jpeg", "webp"] {
                        let path = directory.join(format!("avatar.{extension}"));
                        if path.is_file() {
                            if let Err(error) = std::fs::remove_file(&path) {
                                failed = Some(format!("Не удалось удалить старый аватар: {error}"));
                                break;
                            }
                        }
                    }
                    app.notice = failed.or_else(|| Some("Возвращена автоматическая иконка загрузчика.".to_owned()));
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SaveInstanceSettings => {
            let Some(instance_id) = app.instance_settings_id.clone() else {
                app.notice = Some("Сначала выбери сборку.".to_owned());
                return iced::Task::none();
            };
            let Some(index) = app.data.instances.iter().position(|item| item.id.0 == instance_id) else {
                app.notice = Some("Сборка больше не существует.".to_owned());
                return iced::Task::none();
            };
            let mut candidate = app.data.instances[index].clone();
            if !app.instance_settings_loader.is_valid_for(candidate.platform) {
                app.notice = Some("Этот загрузчик несовместим с выбранной платформой.".to_owned());
                return iced::Task::none();
            }
            candidate.loader = app.instance_settings_loader;
            if candidate.loader != app.data.instances[index].loader {
                candidate.loader_version = None;
            }
            if let Err(error) = candidate.validate() {
                app.notice = Some(format!("Не удалось сохранить загрузчик: {error}"));
                return iced::Task::none();
            }
            if let Err(error) = app.instance_settings.validate() {
                app.notice = Some(error);
                return iced::Task::none();
            }
            if let Err(error) = store::save_instance_settings(&instance_id, &app.instance_settings) {
                app.notice = Some(error);
                return iced::Task::none();
            }
            if let Err(error) = store::save_instance_metadata(&candidate) {
                app.notice = Some(format!("Настройки запуска сохранены, но не удалось применить загрузчик: {error}"));
                return iced::Task::none();
            }
            app.data.instances[index] = candidate;
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Настройки сохранены, но state.json не обновился: {error}"))
                .or_else(|| Some("Настройки сборки сохранены. Изменения применятся при следующем запуске.".to_owned()));
        }
        Message::InstanceMemoryMinChanged(value) => app.instance_settings.memory_min = value,
        Message::InstanceMemoryMaxChanged(value) => app.instance_settings.memory_max = value,
        Message::InstanceJavaPathChanged(value) => app.instance_settings.java_path = value,
        Message::PickInstanceJava => {
            return iced::Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Выбери Java executable")
                        .pick_file()
                        .await
                        .map(|file| file.path().to_string_lossy().into_owned())
                },
                Message::InstanceJavaPicked,
            );
        }
        Message::InstanceJavaPicked(path) => {
            if let Some(path) = path {
                app.instance_settings.java_path = path;
            }
        }
        Message::InstanceJvmArgsChanged(value) => app.instance_settings.jvm_args = value,
        Message::InstanceGameArgsChanged(value) => app.instance_settings.game_args = value,
        Message::InstanceResolutionWidthChanged(value) => app.instance_settings.resolution_width = value,
        Message::InstanceResolutionHeightChanged(value) => app.instance_settings.resolution_height = value,
        Message::InstanceEnvironmentChanged(value) => app.instance_settings.environment_variables = value,
        Message::InstanceLoaderChanged(loader) => app.instance_settings_loader = loader,
        Message::RefreshInstanceContent => {
            if let Some(instance_id) = app.instance_settings_id.clone() {
                app.instance_worlds = store::list_instance_folder(&instance_id, "saves").unwrap_or_default();
                app.instance_screenshots = store::list_instance_folder(&instance_id, "screenshots").unwrap_or_default();
                app.instance_servers = match crate::instance_tools::list_servers(&instance_id) {
                    Ok(servers) => servers,
                    Err(error) => {
                        app.notice = Some(error);
                        Vec::new()
                    }
                };
                if app.data.instances.iter().any(|item| item.id.0 == instance_id && item.platform == GamePlatform::Java) {
                    return iced::Task::perform(
                        mods::local_files_async(instance_id.clone()),
                        move |result| Message::LocalModFilesLoaded(instance_id, result),
                    );
                }
            }
        }
        Message::CreateWorld(instance_id) => {
            app.notice = Some("Открываю эту сборку. Создание мира выполняется внутри Minecraft: Одиночная игра → Создать новый мир.".to_owned());
            return update(app, Message::LaunchInstance(instance_id));
        }
        Message::DeleteInstanceWorld(instance_id, world_name) => {
            match store::remove_instance_world(&instance_id, &world_name) {
                Ok(()) => {
                    app.instance_worlds = store::list_instance_folder(&instance_id, "saves").unwrap_or_default();
                    app.notice = Some(format!("Мир «{world_name}» удалён."));
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::DeleteInstanceScreenshot(instance_id, file_name) => {
            match store::remove_instance_screenshot(&instance_id, &file_name) {
                Ok(()) => {
                    app.instance_screenshots = store::list_instance_folder(&instance_id, "screenshots").unwrap_or_default();
                    app.notice = Some(format!("Скриншот «{file_name}» удалён."));
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::OpenInstanceFolder(instance_id, folder) => {
            app.notice = Some(match store::open_instance_folder(&instance_id, &folder) {
                Ok(()) => format!("Открываю каталог {folder}."),
                Err(error) => error,
            });
        }
        Message::ServerNameChanged(value) => app.server_name_input = value,
        Message::ServerAddressChanged(value) => app.server_address_input = value,
        Message::AddServer => {
            let Some(instance_id) = app.instance_settings_id.clone() else { return iced::Task::none() };
            match crate::instance_tools::add_server(&instance_id, &app.server_name_input, &app.server_address_input) {
                Ok(servers) => {
                    app.instance_servers = servers;
                    app.server_name_input.clear();
                    app.server_address_input.clear();
                    app.notice = Some("Сервер добавлен в servers.dat этой сборки.".to_owned());
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::RemoveServer(instance_id, index) => {
            match crate::instance_tools::remove_server(&instance_id, index) {
                Ok(servers) => {
                    app.instance_servers = servers;
                    app.notice = Some("Сервер удалён из списка.".to_owned());
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::RemoveInstalledModFile(instance_id, file_name) => {
            match mods::remove_file(&instance_id, &file_name) {
                Ok(()) => {
                    app.installed_mods = mods::installed(&instance_id).unwrap_or_default();
                    app.notice = Some(format!("Мод {} удалён из сборки.", file_name));
                    return iced::Task::perform(
                        mods::local_files_async(instance_id.clone()),
                        move |result| Message::LocalModFilesLoaded(instance_id, result),
                    );
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SetInstalledModEnabled(instance_id, file_name, enabled) => {
            match mods::set_enabled(&instance_id, &file_name, enabled) {
                Ok(updated_name) => {
                    app.installed_mods = mods::installed(&instance_id).unwrap_or_default();
                    app.notice = Some(if enabled {
                        format!("Мод включён: {updated_name}")
                    } else {
                        format!("Мод отключён, файл сохранён: {updated_name}")
                    });
                    return iced::Task::perform(
                        mods::local_files_async(instance_id.clone()),
                        move |result| Message::LocalModFilesLoaded(instance_id, result),
                    );
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::LocalModFilesLoaded(instance_id, result) => {
            if app.mod_target_instance.as_deref() == Some(instance_id.as_str())
                || app.instance_settings_id.as_deref() == Some(instance_id.as_str())
            {
                match result {
                    Ok(files) => {
                        app.mod_icon_handles = files.iter()
                            .filter_map(|item| item.icon_data.as_ref().map(|bytes| {
                                (item.file_name.clone(), image::Handle::from_bytes(bytes.clone()))
                            }))
                            .collect();
                        app.local_mod_files = files;
                        app.installed_mods_visible = 24;
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::InstalledModsFilterChanged(value) => {
            app.installed_mod_filter = value;
            app.installed_mods_visible = 24;
        }
        Message::ShowMoreInstalledMods => {
            app.installed_mods_visible = app.installed_mods_visible.saturating_add(24);
        }
        Message::OpenInstanceMods(target_id) => {
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == target_id && supports_mod_catalog(item))
                .cloned()
            else {
                app.notice = Some("Для Vanilla установка модов недоступна. Выбери Fabric, Forge, NeoForge, Quilt или Horizon.".to_owned());
                return iced::Task::none();
            };
            app.page = Page::Catalog;
            app.notice = None;
            return start_catalog_search(app, instance);
        }
        Message::ModsSearched(target_id, result) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str()) {
                app.mods_busy = false;
                match result {
                    Ok(results) => {
                        app.mod_results = results;
                        app.mods_error = None;
                        return iced::Task::perform(
                            mods::refresh_installed_icons(target_id.clone()),
                            move |result| Message::InstalledModIconsLoaded(target_id, result),
                        );
                    }
                    Err(error) => {
                        app.mod_results.clear();
                        app.mods_error = Some(error);
                    }
                }
            }
        }
        Message::InstalledModIconsLoaded(target_id, result) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str()) {
                if let Ok(installed) = result {
                    app.installed_mods = installed;
                    return iced::Task::perform(
                        mods::local_files_async(target_id.clone()),
                        move |result| Message::LocalModFilesLoaded(target_id, result),
                    );
                }
            }
        }
        Message::HorizonModsSearched(target_id, result) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str()) {
                app.mods_busy = false;
                match result {
                    Ok(results) => {
                        app.horizon_mod_results = results;
                        app.mods_error = None;
                    }
                    Err(error) => {
                        app.horizon_mod_results.clear();
                        app.mods_error = Some(error);
                    }
                }
            }
        }
        Message::InstallMod(project_id) => {
            if app.mods_busy {
                app.notice = Some("Дождись завершения текущего поиска или установки.".to_owned());
                return iced::Task::none();
            }
            let Some(target_id) = app.mod_target_instance.clone() else {
                app.notice = Some("Сначала выбери Java-сборку.".to_owned());
                return iced::Task::none();
            };
            let Some(instance) = app.data.instances.iter().find(|item| item.id.0 == target_id).cloned() else {
                app.notice = Some("Выбранная сборка не найдена.".to_owned());
                return iced::Task::none();
            };
            app.mods_busy = true;
            app.mods_busy_project = Some(project_id.clone());
            app.notice = Some("Скачиваю мод и проверяю контрольную сумму…".to_owned());
            return iced::Task::perform(
                mods::install(instance, project_id),
                move |result| Message::ModInstallFinished(target_id, result),
            );
        }
        Message::ModInstallFinished(target_id, result) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str()) {
                app.mods_busy = false;
                app.mods_busy_project = None;
                match result {
                    Ok(installed) => {
                        let added = installed.iter().filter(|item| item.dependency).count();
                        app.installed_mods = installed;
                        app.notice = Some(if added > 0 {
                            format!("Мод установлен. Также добавлено обязательных зависимостей: {added}.")
                        } else {
                            "Мод успешно установлен в выбранную сборку.".to_owned()
                        });
                        return iced::Task::perform(
                            mods::local_files_async(target_id.clone()),
                            move |result| Message::LocalModFilesLoaded(target_id, result),
                        );
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::RemoveMod(target_id, project_id) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str()) {
                match mods::remove(&target_id, &project_id) {
                    Ok(installed) => {
                        app.installed_mods = installed;
                        app.notice = Some("Мод удалён из этой сборки.".to_owned());
                        return iced::Task::perform(
                            mods::local_files_async(target_id.clone()),
                            move |result| Message::LocalModFilesLoaded(target_id, result),
                        );
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::InstallHorizonMod(project_id) => {
            if app.mods_busy {
                app.notice = Some("Дождись завершения текущего поиска или установки.".to_owned());
                return iced::Task::none();
            }
            let Some(target_id) = app.mod_target_instance.clone() else {
                app.notice = Some("Сначала выбери Horizon-сборку.".to_owned());
                return iced::Task::none();
            };
            let Some(instance) = app.data.instances.iter()
                .find(|item| item.id.0 == target_id
                    && matches!(item.platform, GamePlatform::Horizon | GamePlatform::HorizonOffline))
                .cloned()
            else {
                app.notice = Some("Выбранная сборка не является Horizon.".to_owned());
                return iced::Task::none();
            };
            app.mods_busy = true;
            app.mods_busy_project = Some(project_id.clone());
            app.notice = Some("Скачиваю HMOD и проверяю SHA-256 по реестру Horizon…".to_owned());
            return iced::Task::perform(
                horizon_mods::install(instance, project_id),
                move |result| Message::HorizonModInstallFinished(target_id, result),
            );
        }
        Message::HorizonModInstallFinished(target_id, result) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str()) {
                app.mods_busy = false;
                app.mods_busy_project = None;
                match result {
                    Ok(installed) => {
                        app.horizon_installed_mods = installed;
                        app.notice = Some("Horizon-мод установлен и включён. Перезапусти игру, чтобы он загрузился.".to_owned());
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::RemoveHorizonMod(target_id, project_id) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str())
                || app.instance_settings_id.as_deref() == Some(target_id.as_str())
            {
                match horizon_mods::remove(&target_id, &project_id) {
                    Ok(installed) => {
                        app.horizon_installed_mods = installed;
                        app.notice = Some("Horizon-мод удалён из этой сборки.".to_owned());
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::SetHorizonModEnabled(target_id, project_id, enabled) => {
            if app.mod_target_instance.as_deref() == Some(target_id.as_str())
                || app.instance_settings_id.as_deref() == Some(target_id.as_str())
            {
                match horizon_mods::set_mod_enabled(&target_id, &project_id, enabled) {
                    Ok(installed) => {
                        app.horizon_installed_mods = installed;
                        app.notice = Some(if enabled {
                            "Horizon-мод включён. Перезапусти игру, чтобы применить изменение.".to_owned()
                        } else {
                            "Horizon-мод отключён. Файл сохранён в сборке.".to_owned()
                        });
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::InstanceNameChanged(value) => app.instance_name = value,
        Message::InstanceDescriptionChanged(value) => app.instance_description = value,
        Message::CreateMemoryMinChanged(value) => app.create_memory_min = value,
        Message::CreateMemoryMaxChanged(value) => app.create_memory_max = value,
        Message::CreateJavaPathChanged(value) => app.create_java_path = value,
        Message::PickCreateJava => {
            return iced::Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Выбери Java executable")
                        .pick_file()
                        .await
                        .map(|file| file.path().to_string_lossy().into_owned())
                },
                Message::CreateJavaPicked,
            );
        }
        Message::CreateJavaPicked(path) => {
            if let Some(path) = path {
                app.create_java_path = path;
            }
        }
        Message::JavaRuntimeSourceChanged(source) => {
            app.data.settings.java_runtime_source = source;
            app.create_java_path = if source == store::JavaRuntimeSource::Custom {
                app.data.settings.java_default_path.clone()
            } else {
                String::new()
            };
        }
        Message::JavaDefaultPathChanged(value) => {
            app.data.settings.java_default_path = value.clone();
            if !app.show_instance_creator {
                app.create_java_path = value;
            }
        }
        Message::PickDefaultJava => {
            return iced::Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Выбери Java executable по умолчанию")
                        .pick_file()
                        .await
                        .map(|file| file.path().to_string_lossy().into_owned())
                },
                Message::DefaultJavaPicked,
            );
        }
        Message::DefaultJavaPicked(path) => {
            if let Some(path) = path {
                app.data.settings.java_default_path = path.clone();
                if !app.show_instance_creator {
                    app.create_java_path = path;
                }
            }
        }
        Message::JavaDefaultMemoryMinChanged(value) => {
            app.data.settings.java_default_memory_min = value.clone();
            if !app.show_instance_creator {
                app.create_memory_min = value;
            }
        }
        Message::JavaDefaultMemoryMaxChanged(value) => {
            app.data.settings.java_default_memory_max = value.clone();
            if !app.show_instance_creator {
                app.create_memory_max = value;
            }
        }
        Message::JavaDefaultJvmArgsChanged(value) => app.data.settings.java_default_jvm_args = value,
        Message::SaveJavaDefaults => {
            let settings = &app.data.settings;
            if settings.java_runtime_source == store::JavaRuntimeSource::Custom
                && settings.java_default_path.trim().is_empty()
            {
                app.notice = Some("Выбран собственный Java runtime, но путь к java не указан.".to_owned());
                return iced::Task::none();
            }
            let validation = store::InstanceSettings {
                memory_min: if settings.java_default_memory_min.trim().is_empty() {
                    "1G".to_owned()
                } else {
                    settings.java_default_memory_min.trim().to_owned()
                },
                memory_max: if settings.java_default_memory_max.trim().is_empty() {
                    "4G".to_owned()
                } else {
                    settings.java_default_memory_max.trim().to_owned()
                },
                java_path: if settings.java_runtime_source == store::JavaRuntimeSource::Custom {
                    settings.java_default_path.trim().to_owned()
                } else {
                    String::new()
                },
                jvm_args: settings.java_default_jvm_args.clone(),
                ..store::InstanceSettings::default()
            };
            if let Err(error) = validation.validate() {
                app.notice = Some(error);
                return iced::Task::none();
            }
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Не удалось сохранить Java settings: {error}"))
                .or_else(|| Some("Общие настройки Java сохранены. Новые сборки будут использовать эти значения; существующие сборки не изменены.".to_owned()));
        }
        Message::InstanceVersionChanged(value) => app.instance_version = value,
        Message::VersionQueryChanged(value) => app.version_query = value,
        Message::SetVersionFilter(filter, enabled) => {
            match filter {
                VersionFilter::Release => app.show_release_versions = enabled,
                VersionFilter::Snapshot => app.show_snapshot_versions = enabled,
                VersionFilter::Beta => app.show_beta_versions = enabled,
                VersionFilter::Alpha => app.show_alpha_versions = enabled,
            }
        }
        Message::VersionSelected(value) => {
            app.instance_version = value;
            app.notice = None;
        }
        Message::ReloadVersionCatalog => {
            let platform = app.platform.into();
            app.versions_busy = true;
            app.versions_error = None;
            return iced::Task::perform(
                game::available_versions(platform),
                move |result| Message::VersionCatalogLoaded(platform, result),
            );
        }
        Message::VersionCatalogLoaded(platform, result) => {
            if platform == app.platform.into() {
                app.versions_busy = false;
                app.version_platform = Some(platform);
                match result {
                    Ok(choices) => {
                        app.version_choices = choices;
                        app.versions_error = None;
                    }
                    Err(error) => {
                        app.version_choices.clear();
                        app.versions_error = Some(error);
                    }
                }
            }
        }
        Message::OpenCreateInstance => {
            app.show_instance_creator = true;
            app.notice = None;
            if app.version_platform != Some(app.platform.into()) {
                let platform = app.platform.into();
                app.versions_busy = true;
                app.versions_error = None;
                return iced::Task::perform(
                    game::available_versions(platform),
                    move |result| Message::VersionCatalogLoaded(platform, result),
                );
            }
        }
        Message::CloseCreateInstance => {
            app.show_instance_creator = false;
        }
        Message::CreateInstance => {
            let name = app.instance_name.trim().to_owned();
            let description = app.instance_description.trim().to_owned();
            let version = app.instance_version.trim().to_owned();
            let (automatic_min, automatic_max) = if app.loader == LoaderKind::Vanilla
                && app.client == ClientDistribution::Vanilla
            {
                ("1G", "4G")
            } else {
                ("2G", "6G")
            };
            let global_min = app.data.settings.java_default_memory_min.trim();
            let global_max = app.data.settings.java_default_memory_max.trim();
            let java_path = if app.create_java_path.trim().is_empty()
                && app.data.settings.java_runtime_source == store::JavaRuntimeSource::Custom
            {
                app.data.settings.java_default_path.trim().to_owned()
            } else {
                app.create_java_path.trim().to_owned()
            };
            if app.data.settings.java_runtime_source == store::JavaRuntimeSource::Custom
                && java_path.is_empty()
            {
                app.notice = Some("Для пользовательского Java runtime выбери путь к java в настройках или в форме сборки.".to_owned());
                return iced::Task::none();
            }
            let settings = store::InstanceSettings {
                memory_min: if !app.create_memory_min.trim().is_empty() {
                    app.create_memory_min.trim().to_owned()
                } else if !global_min.is_empty() {
                    global_min.to_owned()
                } else {
                    automatic_min.to_owned()
                },
                memory_max: if !app.create_memory_max.trim().is_empty() {
                    app.create_memory_max.trim().to_owned()
                } else if !global_max.is_empty() {
                    global_max.to_owned()
                } else {
                    automatic_max.to_owned()
                },
                java_path,
                jvm_args: app.data.settings.java_default_jvm_args.clone(),
                ..store::InstanceSettings::default()
            };

            if name.is_empty() || version.is_empty() {
                app.notice = Some("Укажи название сборки и версию Minecraft.".into());
                return iced::Task::none();
            }
            if app.client == ClientDistribution::Glowstone
                && (app.platform != PlatformChoice::Java
                    || version != "1.21.1"
                    || app.loader != LoaderKind::Fabric)
            {
                app.notice = Some(
                    "Для тестовой версии Glowstone выбери Minecraft 1.21.1 и Fabric.".into(),
                );
                return iced::Task::none();
            }
            if let Err(error) = settings.validate() {
                app.notice = Some(error);
                return iced::Task::none();
            }
            match store::create_instance_with_client(
                name,
                description,
                version,
                app.platform.into(),
                app.client,
                app.loader,
            ) {
                Ok(instance) => {
                    let instance_id = instance.id.0.clone();
                    if let Err(error) = store::save_instance_settings(&instance_id, &settings) {
                        app.notice = Some(format!("Сборка создана, но настройки Java не сохранены: {error}"));
                        return iced::Task::none();
                    }
                    app.data.settings.selected_instance_id = Some(instance_id);
                    app.data.instances.push(instance);
                    match store::save(&app.data) {
                        Ok(()) => {
                            app.instance_name.clear();
                            app.instance_description.clear();
                            app.create_java_path = if app.data.settings.java_runtime_source == store::JavaRuntimeSource::Custom {
                                app.data.settings.java_default_path.clone()
                            } else {
                                String::new()
                            };
                            app.create_memory_min = app.data.settings.java_default_memory_min.clone();
                            app.create_memory_max = app.data.settings.java_default_memory_max.clone();
                            app.show_instance_creator = false;
                            app.notice = Some("Сборка создана и сохранена.".into());
                        }
                        Err(error) => {
                            app.notice = Some(format!("Сборка создана в памяти, но не сохранена: {error}"));
                        }
                    }
                }
                Err(error) => app.notice = Some(error),
            }
            app.page = Page::Instances;
        }
        Message::SelectInstance(id) => {
            if app.data.instances.iter().any(|instance| instance.id.0 == id) {
                app.data.settings.selected_instance_id = Some(id.clone());
                app.notice = store::save(&app.data)
                    .err()
                    .map(|error| format!("Не удалось сохранить выбранную сборку: {error}"))
                    .or_else(|| Some("Сборка выбрана.".into()));
                if app.data.settings.discord_rpc_enabled {
                    let selected_name = app.data.instances.iter()
                        .find(|item| item.id.0 == id)
                        .map(|item| item.name.clone())
                        .unwrap_or_else(|| "Сборка Minecraft".to_owned());
                    return discord_presence_task(
                        true,
                        "GlowstoneCL".to_owned(),
                        format!("Выбрана сборка: {selected_name}"),
                    );
                }
            }
        }
        Message::LaunchInstance(id) => {
            if app.launch_busy.is_some() {
                app.notice = Some("Другая сборка уже запускается. Дождись завершения операции.".into());
                return iced::Task::none();
            }
            let Some(instance) = app.data.instances.iter().find(|item| item.id.0 == id).cloned() else {
                app.notice = Some("Сборка не найдена.".into());
                return iced::Task::none();
            };
            let Some(selected_id) = app.data.settings.selected_account_id.as_deref() else {
                app.notice = Some("Сначала выбери игровой аккаунт в разделе «Аккаунты».".into());
                return iced::Task::none();
            };
            let Some(account) = app.data.accounts.iter().find(|item| item.id == selected_id).cloned() else {
                app.notice = Some("Выбранный аккаунт не найден. Выбери аккаунт заново.".into());
                return iced::Task::none();
            };

            app.launch_busy = Some(id.clone());
            app.launch_console_open = true;
            app.launch_error = None;
            app.launch_output.clear();
            app.launch_status = format!(
                "Запускается {} · Minecraft {}",
                instance.platform.label(),
                instance.game_version
            );
            if let Ok(mut lines) = app.launch_log.lock() {
                lines.clear();
            }
            game::push_launch_log(
                &app.launch_log,
                format!("=== Запуск {} · {} ===", instance.name, instance.game_version),
            );
            app.notice = Some(format!(
                "Подготовка {} {}. Подробности отображаются в окне запуска…",
                instance.platform.label(),
                instance.game_version
            ));
            let client_id = app.client_id.clone();
            let launch_log = app.launch_log.clone();
            let game_name = instance.name.clone();
            let launch_message_id = id.clone();
            let social_activity = match instance.platform.clone() {
                GamePlatform::Java => "Minecraft Java",
                GamePlatform::Horizon => "Minecraft Horizon",
                GamePlatform::HorizonOffline => "Horizon Offline",
            };
            let social_version = instance.game_version.clone();
            let social_instance_name = instance.name.clone();
            let launch_task = iced::Task::perform(
                game::launch_instance(instance, account, client_id, launch_log),
                move |result| Message::LaunchFinished(launch_message_id, result),
            );
            let mut tasks = vec![launch_task];
            if let Some(client) = app.social_client.clone() {
                let status = app.social_status.clone();
                let visibility = app.social_visibility.clone();
                tasks.push(iced::Task::perform(
                    async move {
                        client.set_presence(
                            &status,
                            Some(social_activity),
                            Some(&social_version),
                            Some(&social_instance_name),
                            &visibility,
                        ).await
                    },
                    Message::SocialPresenceFinished,
                ));
            }
            if app.data.settings.discord_rpc_enabled {
                tasks.push(discord_presence_task(
                    true,
                    "Играет в Minecraft".to_owned(),
                    game_name,
                ));
            }
            let instance_minimize = store::load_instance_settings(&id)
                .map(|settings| settings.minimize_to_tray_on_launch)
                .unwrap_or(false);
            if app.data.settings.minimize_to_tray_on_launch || instance_minimize {
                match crate::tray::ensure() {
                    Ok(()) => {
                        app.tray_active = true;
                        tasks.push(iced::window::oldest().then(|window_id| {
                            match window_id {
                                Some(window_id) => iced::window::set_mode(window_id, iced::window::Mode::Hidden),
                                None => iced::Task::none(),
                            }
                        }));
                    }
                    Err(error) => {
                        app.notice = Some(format!("{error} Игра продолжит запускаться в обычном окне."));
                    }
                }
            }
            return iced::Task::batch(tasks);
        }
        Message::LaunchFinished(id, result) => {
            if app.launch_busy.as_deref() == Some(id.as_str()) {
                app.launch_busy = None;
            }
            match result {
                Ok(outcome) => {
                    app.recent_plays = store::load_recent_plays();
                    if let Some(instance) = app.data.instances.iter_mut().find(|item| item.id.0 == outcome.instance_id) {
                        instance.state = InstanceState::Ready;
                    }
                    let save_error = store::save(&app.data).err();
                    let mut exit_text = match outcome.exit_code {
                        Some(0) => {
                            app.launch_status = "Игра закрылась без ошибок".to_owned();
                            "Игра завершилась штатно.".to_owned()
                        }
                        Some(code) => {
                            let message = format!("Игровой процесс завершился с кодом {code}.");
                            app.launch_status = message.clone();
                            app.launch_error = Some(message.clone());
                            game::push_launch_log(&app.launch_log, format!("ОШИБКА: {message}"));
                            if app.data.settings.telemetry_enabled {
                                let _ = store::append_local_diagnostic(&message);
                            }
                            format!("{message} Файлы сборки установлены.")
                        }
                        None => {
                            app.launch_status = "Игровой процесс завершился".to_owned();
                            "Игровой процесс завершился. Файлы сборки установлены.".to_owned()
                        }
                    };
                    if let Some(notice) = outcome.notice {
                        exit_text.push(' ');
                        exit_text.push_str(&notice);
                    }
                    app.notice = Some(match save_error {
                        Some(error) => format!("{exit_text} Не удалось сохранить состояние сборки: {error}"),
                        None => exit_text,
                    });
                    game::push_launch_log(&app.launch_log, app.launch_status.clone());
                }
                Err(error) => {
                    app.launch_status = "Ошибка запуска".to_owned();
                    app.launch_error = Some(error.clone());
                    game::push_launch_log(&app.launch_log, format!("ОШИБКА: {error}"));
                    if app.data.settings.telemetry_enabled {
                        let _ = store::append_local_diagnostic(&error);
                    }
                    app.notice = Some(error);
                }
            }
            if let Ok(lines) = app.launch_log.lock() {
                app.launch_output = lines.clone();
            }
            let mut restore_tasks = Vec::new();
            if let Some(client) = app.social_client.clone() {
                let status = app.social_status.clone();
                let visibility = app.social_visibility.clone();
                restore_tasks.push(iced::Task::perform(
                    async move {
                        client.set_presence(&status, Some("GlowstoneCL"), None, None, &visibility).await
                    },
                    Message::SocialPresenceFinished,
                ));
            }
            if app.data.settings.discord_rpc_enabled {
                restore_tasks.push(discord_presence_task(
                    true,
                    "GlowstoneCL".to_owned(),
                    "Выбирает сборку Minecraft".to_owned(),
                ));
            }
            if !restore_tasks.is_empty() {
                return iced::Task::batch(restore_tasks);
            }
        }
        Message::DeleteInstance(id) => {
            if app.launch_busy.as_deref() == Some(id.as_str()) {
                app.notice = Some("Нельзя удалить сборку, пока она запущена.".into());
                return iced::Task::none();
            }
            match store::remove_instance(&id) {
                Ok(()) => {
                    app.data.instances.retain(|instance| instance.id.0 != id);
                    if app.data.settings.selected_instance_id.as_deref() == Some(id.as_str()) {
                        app.data.settings.selected_instance_id = None;
                    }
                    app.notice = store::save(&app.data)
                        .err()
                        .map(|error| format!("Не удалось сохранить удаление: {error}"))
                        .or_else(|| Some("Сборка удалена из библиотеки. Её файлы и миры сохранены в локальной корзине.".into()));
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::OfflineNameChanged(value) => app.offline_name = value,
        Message::AddOfflineAccount => {
            match store::create_offline_account(&app.offline_name) {
                Ok(account) => {
                    if app.data.accounts.iter().any(|item| item.id == account.id) {
                        app.data.settings.selected_account_id = Some(account.id.clone());
                        app.notice = store::save(&app.data)
                            .err()
                            .map(|error| format!("Не удалось выбрать профиль: {error}"))
                            .or_else(|| Some("Этот offline-профиль уже добавлен и выбран.".into()));
                    } else {
                        app.data.settings.selected_account_id = Some(account.id.clone());
                        app.data.accounts.push(account);
                        app.offline_name.clear();
                        app.notice = store::save(&app.data)
                            .err()
                            .map(|error| format!("Профиль добавлен, но не сохранён: {error}"))
                            .or_else(|| Some("Offline-профиль добавлен.".into()));
                    }
                }
                Err(error) => app.notice = Some(error),
            }
            app.page = Page::Accounts;
        }
        Message::SelectAccount(id) => {
            if app.data.accounts.iter().any(|account| account.id == id) {
                app.data.settings.selected_account_id = Some(id.clone());
                app.wardrobe_account_id = Some(id);
                refresh_wardrobe(app);
                app.notice = store::save(&app.data)
                    .err()
                    .map(|error| format!("Не удалось сохранить активный аккаунт: {error}"))
                    .or_else(|| Some("Активный аккаунт изменён.".into()));
                if app.page == Page::Social {
                    app.social_busy = false;
                    app.social_client = None;
                    app.social_user = None;
                    app.social_profile_id = None;
                    app.social_friends.clear();
                    app.social_requests.clear();
                    app.social_invites.clear();
                    return social_connect_task(app);
                }
            }
        }
        Message::DeleteAccount(id) => {
            if let Some(account) = app.data.accounts.iter().find(|item| item.id == id) {
                if account.kind == AccountKind::Microsoft {
                    store::remove_refresh_token(&account.id);
                }
            }
            let social_server = app.data.settings.social_server_url.clone();
            if !social_server.is_empty() {
                store::remove_social_identity_key(&social_server, &id);
            }
            if app.social_profile_id.as_deref() == Some(id.as_str())
                || app.data.settings.selected_account_id.as_deref() == Some(id.as_str())
            {
                app.social_busy = false;
                app.social_client = None;
                app.social_user = None;
                app.social_profile_id = None;
                app.social_friends.clear();
                app.social_requests.clear();
                app.social_invites.clear();
            }
            app.data.accounts.retain(|account| account.id != id);
            if app.data.settings.selected_account_id.as_deref() == Some(id.as_str()) {
                app.data.settings.selected_account_id = None;
            }
            app.notice = store::save(&app.data)
                .err()
                .map(|error| format!("Не удалось сохранить удаление: {error}"))
                .or_else(|| Some("Аккаунт удалён из GlowstoneCL.".into()));
        }
        Message::SelectWardrobeAccount(account_id) => {
            if app.data.accounts.iter().any(|account| account.id == account_id) {
                app.wardrobe_account_id = Some(account_id);
                app.wardrobe_selected_skin_id = None;
                app.skin_name.clear();
                refresh_wardrobe(app);
                refresh_capes(app);
                app.notice = None;
                if let Some(account) = wardrobe_account(app)
                    .filter(|account| account.kind == AccountKind::Microsoft)
                    .cloned()
                {
                    let uuid = account.uuid.clone();
                    return iced::Task::perform(
                        game::fetch_microsoft_skin(account, app.client_id.clone()),
                        move |result| Message::MicrosoftSkinLoaded(uuid, result),
                    );
                }
            } else {
                app.notice = Some("Игровой аккаунт не найден.".into());
            }
        }
        Message::CapeNameChanged(value) => app.cape_name = value,
        Message::PickCapeFile => {
            let Some(account_id) = app.wardrobe_account_id.as_deref() else {
                app.notice = Some("Сначала выбери игровой аккаунт.".into());
                return iced::Task::none();
            };
            let Some(account) = app.data.accounts.iter().find(|account| account.id == account_id) else {
                app.notice = Some("Выбранный игровой аккаунт не найден.".into());
                return iced::Task::none();
            };
            let account_id = account.id.clone();
            let account_uuid = account.uuid.clone();
            let requested_name = app.cape_name.clone();
            app.notice = Some("Выбери PNG или GIF: от 64×32 до 1024×512 пикселей, пропорция 2:1.".into());
            return iced::Task::perform(
                async move {
                    let picked = rfd::AsyncFileDialog::new()
                        .add_filter("Glowstone cape (PNG/GIF)", &["png", "gif"])
                        .pick_file()
                        .await;
                    match picked {
                        Some(file) => {
                            let file_name = file.file_name();
                            let bytes = file.read().await;
                            Ok(Some((file_name, bytes)))
                        }
                        None => Ok(None),
                    }
                },
                move |result| Message::CapeFilePicked {
                    account_id,
                    account_uuid,
                    requested_name,
                    result,
                },
            );
        }
        Message::CapeFilePicked { account_id, account_uuid, requested_name, result } => {
            match result {
                Ok(Some((file_name, bytes))) => {
                    let fallback_name = file_name.rsplit_once('.')
                        .map(|(stem, _)| stem)
                        .unwrap_or(file_name.as_str());
                    let name = if requested_name.trim().is_empty() {
                        fallback_name.to_owned()
                    } else {
                        requested_name.trim().to_owned()
                    };
                    let import_account_uuid = account_uuid.clone();
                    let import_name = name.clone();
                    return iced::Task::perform(
                        async move { capes::import_cape(&import_account_uuid, &import_name, &bytes) },
                        move |result| Message::CapeImportFinished {
                            account_id,
                            account_uuid,
                            name,
                            result,
                        },
                    );
                }
                Ok(None) => app.notice = None,
                Err(error) => app.notice = Some(error),
            }
        }
        Message::CapeImportFinished { account_id, account_uuid, name, result } => {
            match result {
                Ok(collection) => {
                    let imported_cape = collection.capes.last().cloned();
                    let account_exists = app.data.accounts.iter().any(|account| {
                        account.id == account_id && account.uuid == account_uuid
                    });
                    if account_exists {
                        // An import belongs to the account selected when the file picker
                        // opened. Restore that account so the newly imported cape is visible
                        // even if the user changed the wardrobe account while importing.
                        app.wardrobe_account_id = Some(account_id);
                        app.capes_selected_id = imported_cape.as_ref()
                            .map(|cape| cape.id.clone())
                            .or_else(|| collection.active_cape_id.clone());
                        app.capes_entries = collection.capes;
                        app.capes_active_id = collection.active_cape_id;
                        app.cape_name.clear();
                        refresh_cape_preview(app);
                        let frames = imported_cape.as_ref()
                            .map(|cape| cape.frame_count)
                            .unwrap_or(1);
                        app.notice = Some(if frames > 1 {
                            format!("Анимированный плащ «{name}» добавлен · {frames} кадров.")
                        } else {
                            format!("Плащ «{name}» добавлен в гардероб.")
                        });
                    } else {
                        app.notice = Some(format!(
                            "Плащ «{name}» сохранён, но исходный игровой аккаунт больше не найден. Выбери аккаунт заново."
                        ));
                    }
                }
                Err(error) => app.notice = Some(format!("Не удалось импортировать плащ: {error}")),
            }
        }
        Message::SelectCape(id) => {
            if app.capes_entries.iter().any(|cape| cape.id == id) {
                app.capes_selected_id = Some(id);
                refresh_cape_preview(app);
            }
        }
        Message::ActivateCape(id) => {
            let account_uuid = wardrobe_account(app).map(|account| account.uuid.clone());
            if let Some(account_uuid) = account_uuid {
                match capes::set_active_cape(&account_uuid, &id) {
                    Ok(collection) => {
                        app.capes_entries = collection.capes;
                        app.capes_active_id = collection.active_cape_id;
                        app.capes_selected_id = Some(id);
                        refresh_cape_preview(app);
                        app.notice = Some("Плащ выбран для этого игрового аккаунта.".into());
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::DeleteCape(id) => {
            let account_uuid = wardrobe_account(app).map(|account| account.uuid.clone());
            if let Some(account_uuid) = account_uuid {
                match capes::delete_cape(&account_uuid, &id) {
                    Ok(collection) => {
                        app.capes_entries = collection.capes;
                        app.capes_active_id = collection.active_cape_id;
                        if app.capes_selected_id.as_deref() == Some(id.as_str()) {
                            app.capes_selected_id = app.capes_active_id.clone()
                                .or_else(|| app.capes_entries.first().map(|cape| cape.id.clone()));
                        }
                        refresh_cape_preview(app);
                        app.notice = Some("Плащ удалён из локального гардероба.".into());
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::CopyCapeSourcePath => {
            let account_uuid = wardrobe_account(app).map(|account| account.uuid.clone());
            let Some(account_uuid) = account_uuid else {
                app.notice = Some("Сначала выбери игровой аккаунт.".into());
                return iced::Task::none();
            };
            let Some(cape_id) = app.capes_selected_id.as_deref() else {
                app.notice = Some("Сначала выбери плащ.".into());
                return iced::Task::none();
            };
            match capes::source_file_path(&account_uuid, cape_id) {
                Ok(path) => {
                    app.notice = Some("Путь к подготовленному файлу для Custom Capes скопирован. GIF для игры содержит до 16 кадров; оригинал и полная анимация остаются в коллекции GlowstoneCL.".into());
                    return iced::clipboard::write::<Message>(path.display().to_string());
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SelectCapeGameInstance(id) => {
            if app.data.instances.iter().any(|instance| {
                instance.id.0 == id
                    && instance.platform == GamePlatform::Java
                    && !matches!(instance.loader, LoaderKind::Vanilla)
            }) {
                app.mod_target_instance = Some(id);
            }
        }
        Message::InstallCapeGameMod => {
            if app.cape_mod_installing {
                app.notice = Some("Установка Custom Capes уже выполняется.".into());
                return iced::Task::none();
            }
            let Some(target_id) = app.mod_target_instance.clone().filter(|id| {
                app.data.instances.iter().any(|instance| {
                    instance.id.0 == *id
                        && instance.platform == GamePlatform::Java
                        && !matches!(instance.loader, LoaderKind::Vanilla)
                })
            }) else {
                app.notice = Some("Для Custom Capes нужна Java-сборка с Fabric, Forge, NeoForge или Quilt. Выбери такую сборку ниже.".into());
                return iced::Task::none();
            };
            let Some(instance) = app.data.instances.iter()
                .find(|instance| instance.id.0 == target_id)
                .cloned()
            else {
                app.notice = Some("Выбранная Java-сборка не найдена.".into());
                return iced::Task::none();
            };
            app.cape_mod_installing = true;
            app.notice = Some(format!("Устанавливаю Custom Capes в «{}»…", instance.name));
            return iced::Task::perform(
                mods::install(instance, "ocbOUiHH".to_owned()),
                move |result| Message::CapeGameModInstallFinished(target_id, result),
            );
        }
        Message::CapeGameModInstallFinished(target_id, result) => {
            app.cape_mod_installing = false;
            match result {
                Ok(installed) => {
                    let is_current_target = app.mod_target_instance.as_deref() == Some(target_id.as_str());
                    if is_current_target {
                        app.installed_mods = installed;
                    }
                    let target_name = app.data.instances.iter()
                        .find(|instance| instance.id.0 == target_id)
                        .map(|instance| instance.name.as_str())
                        .unwrap_or("выбранную сборку");
                    app.notice = Some(format!(
                        "Custom Capes установлен в «{target_name}». Запусти эту Java-сборку, открой внутриигровое меню Custom Capes / Wardrobe и импортируй подготовленный PNG/GIF. Кнопка «Скопировать файл для игры» копирует полный путь к файлу. Другим игрокам тоже понадобится этот мод."
                    ));
                    if is_current_target {
                        return iced::Task::perform(
                            mods::local_files_async(target_id.clone()),
                            move |result| Message::LocalModFilesLoaded(target_id, result),
                        );
                    }
                }
                Err(error) => {
                    app.notice = Some(format!("Не удалось установить Custom Capes: {error}"));
                }
            }
        }
        Message::SkinNameChanged(value) => app.skin_name = value,
        Message::RenameNameChanged(value) => app.rename_skin_name = value,
        Message::SkinModelChanged(model) => app.skin_model = model,
        Message::PickSkinFile => {
            let Some(account_id) = app.wardrobe_account_id.as_deref() else {
                app.notice = Some("Сначала выбери игровой аккаунт.".into());
                return iced::Task::none();
            };
            let Some(account) = app.data.accounts.iter().find(|account| account.id == account_id) else {
                app.notice = Some("Выбранный игровой аккаунт не найден.".into());
                return iced::Task::none();
            };
            let account_uuid = account.uuid.clone();
            let requested_name = app.skin_name.clone();
            let model = app.skin_model;
            app.notice = Some("Выбери PNG-файл скина размером 64×64 или 64×32.".into());
            return iced::Task::perform(
                async move {
                    let picked = rfd::AsyncFileDialog::new()
                        .add_filter("Minecraft skin (PNG)", &["png"])
                        .pick_file()
                        .await;
                    match picked {
                        Some(file) => {
                            let file_name = file.file_name();
                            let bytes = file.read().await;
                            Ok(Some((file_name, bytes)))
                        }
                        None => Ok(None),
                    }
                },
                move |result| Message::SkinFilePicked {
                    account_uuid,
                    requested_name,
                    model,
                    result,
                },
            );
        }
        Message::SkinFilePicked { account_uuid, requested_name, model, result } => {
            match result {
                Ok(Some((file_name, bytes))) => {
                    let fallback_name = file_name.rsplit_once('.')
                        .map(|(stem, _)| stem)
                        .unwrap_or(file_name.as_str());
                    let name = if requested_name.trim().is_empty() {
                        fallback_name
                    } else {
                        requested_name.trim()
                    };
                    match store::import_skin(&account_uuid, name, &bytes, model) {
                        Ok(collection) => {
                            let last_skin_id = collection.skins.last().map(|skin| skin.id.clone());
                            let active_skin_id = collection.active_skin_id.clone();
                            let is_current = app.wardrobe_account_id.as_ref()
                                .and_then(|id| app.data.accounts.iter().find(|account| &account.id == id))
                                .is_some_and(|account| account.uuid == account_uuid);
                            if is_current {
                                app.wardrobe_skins = collection.skins;
                                app.wardrobe_active_skin_id = active_skin_id;
                                app.wardrobe_selected_skin_id = last_skin_id;
                                refresh_skin_preview_cache(app);
                                app.rename_skin_name = app.wardrobe_selected_skin_id.as_ref()
                                    .and_then(|id| app.wardrobe_skins.iter().find(|skin| &skin.id == id))
                                    .map(|skin| skin.name.clone())
                                    .unwrap_or_default();
                                app.skin_name.clear();
                            }
                            app.notice = Some(format!("Скин «{name}» добавлен в локальный гардероб."));
                        }
                        Err(error) => app.notice = Some(error),
                    }
                }
                Ok(None) => app.notice = None,
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SelectSkin(id) => {
            if let Some(skin) = app.wardrobe_skins.iter().find(|skin| skin.id == id) {
                app.wardrobe_selected_skin_id = Some(id);
                app.rename_skin_name = skin.name.clone();
                refresh_skin_preview(app);
            }
        }
        Message::ActivateSkin(id) => {
            if let Some(account) = wardrobe_account(app) {
                match store::set_active_skin(&account.uuid, &id) {
                    Ok(collection) => {
                        app.wardrobe_skins = collection.skins;
                        app.wardrobe_active_skin_id = collection.active_skin_id;
                        app.wardrobe_selected_skin_id = Some(id.clone());
                        app.rename_skin_name = app.wardrobe_skins.iter()
                            .find(|skin| skin.id == id)
                            .map(|skin| skin.name.clone())
                            .unwrap_or_default();
                        refresh_skin_preview(app);
                        app.notice = Some("Активный скин выбран в локальном гардеробе этого аккаунта.".into());
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::RenameSelectedSkin => {
            let selected_id = app.wardrobe_selected_skin_id.clone();
            if let (Some(account), Some(skin_id)) = (wardrobe_account(app), selected_id) {
                match store::rename_skin(&account.uuid, &skin_id, &app.rename_skin_name) {
                    Ok(collection) => {
                        app.wardrobe_skins = collection.skins;
                        app.wardrobe_active_skin_id = collection.active_skin_id;
                        app.notice = Some("Название скина обновлено.".into());
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::SetSkinModel(id, model) => {
            if let Some(account) = wardrobe_account(app) {
                match store::set_skin_model(&account.uuid, &id, model) {
                    Ok(collection) => {
                        app.wardrobe_skins = collection.skins;
                        app.wardrobe_active_skin_id = collection.active_skin_id;
                        app.skin_model = model;
                        app.notice = Some(format!("Модель скина изменена: {}.", model.label()));
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::DeleteSkin(id) => {
            if let Some(account) = wardrobe_account(app) {
                match store::delete_skin(&account.uuid, &id) {
                    Ok(collection) => {
                        let next_selected = collection.active_skin_id.clone()
                            .or_else(|| collection.skins.first().map(|skin| skin.id.clone()));
                        app.wardrobe_skins = collection.skins;
                        app.wardrobe_active_skin_id = collection.active_skin_id;
                        if app.wardrobe_selected_skin_id.as_deref() == Some(id.as_str()) {
                            app.wardrobe_selected_skin_id = next_selected;
                            app.rename_skin_name.clear();
                        }
                        app.wardrobe_skin_previews.remove(&id);
                        refresh_skin_preview(app);
                        app.notice = Some("Скин удалён из локального гардероба.".into());
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
        }
        Message::MicrosoftSkinLoaded(account_uuid, result) => {
            let is_current = wardrobe_account(app)
                .is_some_and(|account| account.uuid == account_uuid);
            if is_current {
                match result {
                    Ok(Some((bytes, model))) => {
                        match store::import_skin_if_missing(
                            &account_uuid,
                            "Текущий скин Microsoft",
                            &bytes,
                            model,
                        ) {
                            Ok(collection) => {
                                app.wardrobe_skins = collection.skins;
                                app.wardrobe_active_skin_id = collection.active_skin_id.clone();
                                app.wardrobe_selected_skin_id = collection.active_skin_id
                                    .or_else(|| app.wardrobe_skins.first().map(|skin| skin.id.clone()));
                                app.rename_skin_name = app.wardrobe_selected_skin_id.as_ref()
                                    .and_then(|id| app.wardrobe_skins.iter().find(|skin| &skin.id == id))
                                    .map(|skin| skin.name.clone())
                                    .unwrap_or_default();
                                refresh_skin_preview_cache(app);
                                app.notice = Some("Текущий скин Microsoft-профиля синхронизирован с гардеробом.".into());
                            }
                            Err(error) => app.notice = Some(error),
                        }
                    }
                    Ok(None) => {
                        app.notice = Some("В Minecraft-профиле пока нет установленного скина.".into());
                    }
                    Err(error) => {
                        app.notice = Some(format!("Не удалось получить скин Microsoft-профиля: {error}"));
                    }
                }
            }
        }
        Message::ApplySkin(id) => {
            let Some(account) = wardrobe_account(app).cloned() else {
                app.notice = Some("Сначала выбери игровой аккаунт.".into());
                return iced::Task::none();
            };
            let Some(skin) = app.wardrobe_skins.iter().find(|skin| skin.id == id).cloned() else {
                app.notice = Some("Скин не найден.".into());
                return iced::Task::none();
            };
            if account.kind == AccountKind::Offline {
                match store::set_active_skin(&account.uuid, &id) {
                    Ok(collection) => {
                        app.wardrobe_skins = collection.skins;
                        app.wardrobe_active_skin_id = collection.active_skin_id;
                        app.wardrobe_selected_skin_id = Some(id.clone());
                        app.rename_skin_name = skin.name.clone();
                        refresh_skin_preview(app);
                        app.notice = Some(format!(
                            "Скин «{}» выбран для offline-игры. Он будет применён в Horizon Offline и в совместимых версиях Minecraft Java через Fabric при следующем запуске.",
                            skin.name
                        ));
                    }
                    Err(error) => app.notice = Some(error),
                }
                return iced::Task::none();
            }

            let path = match store::skin_image_path(&account.uuid, &id) {
                Ok(path) => path,
                Err(error) => {
                    app.notice = Some(error);
                    return iced::Task::none();
                }
            };
            let account_uuid = account.uuid.clone();
            app.notice = Some(format!("Загружаю «{}» в профиль Minecraft…", skin.name));
            return iced::Task::perform(
                game::apply_microsoft_skin(account, app.client_id.clone(), path, skin.model),
                move |result| Message::SkinApplied(id.clone(), account_uuid, result),
            );
        }
        Message::SkinApplied(id, account_uuid, result) => {
            match result {
                Ok(()) => {
                    match store::set_active_skin(&account_uuid, &id) {
                        Ok(collection) => {
                            let is_current = wardrobe_account(app)
                                .is_some_and(|account| account.uuid == account_uuid);
                            if is_current {
                                app.wardrobe_skins = collection.skins;
                                app.wardrobe_active_skin_id = collection.active_skin_id;
                                app.wardrobe_selected_skin_id = Some(id);
                                refresh_skin_preview(app);
                            }
                            app.notice = Some("Скин загружен в официальный Minecraft-профиль. При следующем обновлении профиля он будет виден в игре и на других устройствах.".into());
                        }
                        Err(error) => app.notice = Some(format!("Скин отправлен в Minecraft, но не удалось обновить локальный выбор: {error}")),
                    }
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::RotateSkinPreview(delta) => {
            app.wardrobe_angle = (app.wardrobe_angle + delta).rem_euclid(std::f32::consts::TAU);
        }
        Message::MicrosoftClientIdChanged(value) => app.client_id = value,
        Message::SaveMicrosoftClientId => {
            app.data.settings.microsoft_client_id = app.client_id.trim().to_owned();
            app.notice = store::save(&app.data)
                .err()
                .map(|error| format!("Не удалось сохранить Client ID: {error}"))
                .or_else(|| Some("Microsoft Client ID сохранён.".into()));
        }
        Message::StartMicrosoftLogin => {
            app.auth_busy = true;
            let client_id = (!app.client_id.trim().is_empty())
                .then(|| app.client_id.trim().to_owned());

            // Keep the persisted setting in sync with the field. In particular,
            // clearing a previously configured custom ID must switch back to the
            // official Minecraft Launcher public client on this and later launches.
            let persisted_client_id = client_id.clone().unwrap_or_default();
            if app.data.settings.microsoft_client_id != persisted_client_id {
                app.data.settings.microsoft_client_id = persisted_client_id;
                if let Err(error) = store::save(&app.data) {
                    app.auth_busy = false;
                    app.notice = Some(format!("Не удалось сохранить настройки Microsoft: {error}"));
                    return iced::Task::none();
                }
            }

            app.notice = Some("Открываю официальный вход Microsoft в браузере…".into());
            return iced::Task::perform(
                auth::browser_login(client_id),
                Message::BrowserLoginFinished,
            );
        }
        Message::BrowserLoginFinished(result) => {
            app.auth_busy = false;
            match result {
                Ok(login) => {
                    let account_id = login.account.id.clone();
                    app.data.accounts.retain(|current| current.id != account_id);
                    app.data.accounts.push(login.account.clone());
                    app.data.settings.selected_account_id = Some(account_id.clone());
                    app.wardrobe_account_id = Some(account_id.clone());
                    refresh_wardrobe(app);
                    app.device_code = None;

                    let token_status = match store::store_refresh_token(&account_id, &login.refresh_token) {
                        Ok(()) => "Токен обновления сохранён в системном хранилище.",
                        Err(_) => "Не удалось сохранить refresh token в системном хранилище. Для следующего запуска может потребоваться повторный вход.",
                    };
                    let save_status = store::save(&app.data);
                    app.notice = Some(match save_status {
                        Ok(()) => format!("Minecraft-профиль {} подключён. {token_status}", login.account.name),
                        Err(error) => format!("Профиль {} подключён, но список аккаунтов не удалось сохранить: {error}", login.account.name),
                    });
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::DeviceCodeReady(result) => {
            match result {
                Ok(prompt) => {
                    // Mirror Prism Launcher's Device Code fallback: open the Microsoft
                    // verification page and poll in the background without another click.
                    let open_result = webbrowser::open(&prompt.verification_uri);
                    let client_id = app.client_id.trim().to_owned();
                    let device_code = prompt.device_code.clone();
                    let interval = prompt.interval;
                    let expires_in = prompt.expires_in;
                    app.device_code = Some(prompt.clone());
                    app.auth_busy = true;
                    app.notice = Some(match open_result {
                        Ok(()) => "Браузер открыт. Войди в Microsoft — GlowstoneCL сам заметит успешную авторизацию.".to_owned(),
                        Err(error) => format!(
                            "Не удалось автоматически открыть браузер: {error}. Открой {} и введи код {}. Проверка уже запущена.",
                            prompt.verification_uri, prompt.user_code
                        ),
                    });
                    return iced::Task::perform(
                        auth::poll_device_code(client_id, device_code, interval, expires_in),
                        Message::MicrosoftPollFinished,
                    );
                }
                Err(error) => {
                    app.auth_busy = false;
                    app.notice = Some(error);
                }
            }
        }
        Message::OpenMicrosoftVerification => {
            if let Some(prompt) = &app.device_code {
                if let Err(error) = webbrowser::open(&prompt.verification_uri) {
                    app.notice = Some(format!("Не удалось открыть браузер: {error}. Адрес: {}", prompt.verification_uri));
                }
            }
        }
        Message::PollMicrosoftLogin => {
            let Some(prompt) = app.device_code.clone() else {
                app.notice = Some("Сначала запроси код Microsoft.".into());
                return iced::Task::none();
            };
            app.auth_busy = true;
            app.notice = Some("Проверяю подтверждение входа…".into());
            return iced::Task::perform(
                auth::poll_device_code(
                    app.client_id.trim().to_owned(),
                    prompt.device_code,
                    prompt.interval,
                    prompt.expires_in,
                ),
                Message::MicrosoftPollFinished,
            );
        }
        Message::MicrosoftPollFinished(result) => {
            app.auth_busy = false;
            match result {
                Ok(PollResult::SignedIn { account, refresh_token }) => {
                    let account_id = account.id.clone();
                    app.data.accounts.retain(|current| current.id != account_id);
                    app.data.accounts.push(account.clone());
                    app.data.settings.selected_account_id = Some(account_id.clone());
                    app.wardrobe_account_id = Some(account_id.clone());
                    refresh_wardrobe(app);
                    app.device_code = None;

                    let token_status = match store::store_refresh_token(&account_id, &refresh_token) {
                        Ok(()) => "Токен обновления сохранён в системном хранилище.",
                        Err(_) => "Не удалось сохранить refresh token в системном хранилище. Для следующего запуска может потребоваться повторный вход.",
                    };
                    let save_status = store::save(&app.data);
                    app.notice = Some(match save_status {
                        Ok(()) => format!("Minecraft-профиль {} подключён. {token_status}", account.name),
                        Err(error) => format!("Профиль {} подключён, но список аккаунтов не удалось сохранить: {error}", account.name),
                    });
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::ToggleFavorite(id) => {
            if app.data.favorite_instance_ids.iter().any(|favorite| favorite == &id) {
                app.data.favorite_instance_ids.retain(|favorite| favorite != &id);
                app.notice = Some("Сборка удалена из избранного.".to_owned());
            } else if app.data.instances.iter().any(|instance| instance.id.0 == id) {
                app.data.favorite_instance_ids.push(id);
                app.notice = Some("Сборка добавлена в избранное.".to_owned());
            }
            if let Err(error) = store::save(&app.data) {
                app.notice = Some(format!("Не удалось сохранить избранное: {error}"));
            }
        }
        Message::OpenNews(index) => {
            if index < news_entries().len() {
                app.selected_news = Some(index);
                if app.data.settings.animations_enabled && app.page != Page::News {
                    app.page_transition_alpha = 0.30;
                }
                app.page = Page::News;
                app.notice = None;
                if !app.updates_busy {
                    app.updates_busy = true;
                    app.updates_error = None;
                    return iced::Task::perform(updates::fetch_recent_changes(), Message::UpdatesLoaded);
                }
            }
        }
        Message::RefreshRecentPlays => {
            let latest = store::load_recent_plays();
            if latest != app.recent_plays {
                app.recent_plays = latest;
            }
        }
        Message::RefreshLaunchLog => {
            if let Ok(lines) = app.launch_log.lock() {
                app.launch_output = lines.clone();
            }
            let latest = store::load_recent_plays();
            if latest != app.recent_plays {
                app.recent_plays = latest;
            }
        }
        Message::OpenLaunchConsole => app.launch_console_open = true,
        Message::CloseLaunchConsole => {
            // Hiding the window never cancels the game process; the log remains available
            // from the Downloads page and can be reopened at any time.
            app.launch_console_open = false;
        }
        Message::CopyLaunchLog => {
            let contents = app.launch_output.join("\n");
            return iced::clipboard::write::<Message>(contents);
        }
        Message::CopyLaunchError => {
            let contents = app.launch_error.clone().unwrap_or_else(|| "Ошибки запуска не зафиксированы.".to_owned());
            return iced::clipboard::write::<Message>(contents);
        }
        Message::PickBackground => {
            return iced::Task::perform(
                async {
                    let picked = rfd::AsyncFileDialog::new()
                        .add_filter("Изображение", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                        .await;
                    Ok(picked.map(|file| {
                        let path: PathBuf = file.path().to_path_buf();
                        path.to_string_lossy().into_owned()
                    }))
                },
                Message::BackgroundPicked,
            );
        }
        Message::BackgroundPicked(result) => {
            match result {
                Ok(Some(path)) if std::path::Path::new(&path).is_file() => {
                    app.data.settings.background_image = Some(path.clone());
                    app.background = Some(image::Handle::from_path(path));
                    app.notice = store::save(&app.data).err()
                        .map(|error| format!("Фон выбран, но настройки не удалось сохранить: {error}"))
                        .or_else(|| Some("Пользовательский фон установлен.".to_owned()));
                }
                Ok(Some(_)) => app.notice = Some("Файл фона не найден или недоступен.".to_owned()),
                Ok(None) => {}
                Err(error) => app.notice = Some(error),
            }
        }
        Message::ResetBackground => {
            app.data.settings.background_image = None;
            app.background = None;
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Фон сброшен, но настройки не сохранились: {error}"))
                .or_else(|| Some("Возвращён стандартный тёмный фон GlowstoneCL.".to_owned()));
        }
        Message::SetBackgroundPreset(path) => {
            if std::path::Path::new(&path).is_file() {
                app.data.settings.background_image = Some(path.clone());
                app.background = Some(image::Handle::from_path(path));
                app.notice = store::save(&app.data).err()
                    .map(|error| format!("Обои выбраны, но настройки не сохранились: {error}"))
                    .or_else(|| Some("Предустановленные обои применены.".to_owned()));
            }
        }
        Message::ToggleTelemetry(enabled) => {
            app.data.settings.telemetry_enabled = enabled;
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Не удалось сохранить настройку диагностики: {error}"))
                .or_else(|| Some(if enabled {
                    "Локальная диагностика включена. Ошибки будут сохраняться только на этом устройстве.".to_owned()
                } else {
                    "Локальная диагностика выключена.".to_owned()
                }));
        }
        Message::SetLanguage(language) => {
            if matches!(language.as_str(), "ru" | "en") {
                app.data.settings.language = language;
                app.notice = store::save(&app.data).err()
                    .map(|error| format!("Не удалось сохранить язык: {error}"))
                    .or_else(|| Some("Язык интерфейса сохранён. Перевод остальных разделов будет расширяться постепенно.".to_owned()));
            }
        }
        Message::CheckDiscordDiagnostics => {
            app.discord_diagnostics = crate::discord::diagnostics();
            app.notice = Some(app.discord_diagnostics.clone());
        }
        Message::DiscordDiagnosticsLoaded(details) => app.discord_diagnostics = details,
        Message::RetryDiscordRpc => {
            if app.data.settings.discord_rpc_enabled {
                let playing_instance = app.launch_busy.as_deref()
                    .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id));
                let (details, state) = if let Some(instance) = playing_instance {
                    ("Играет в Minecraft".to_owned(), instance.name.clone())
                } else {
                    ("GlowstoneCL".to_owned(), "Выбирает сборку Minecraft".to_owned())
                };
                return discord_presence_task(true, details, state);
            }
        }
        Message::ToggleDiscordRpc(enabled) => {
            if enabled && crate::discord::application_id().is_empty() {
                app.discord_rpc_status = "Нужен общий Application ID".to_owned();
                app.notice = Some(
                    "Для Discord RPC нужно один раз настроить общий Application ID GlowstoneCL. Пользователям лаунчера вводить свои ID не потребуется.".to_owned()
                );
                return iced::Task::none();
            }
            app.data.settings.discord_rpc_enabled = enabled;
            if let Err(error) = store::save(&app.data) {
                app.data.settings.discord_rpc_enabled = !enabled;
                app.notice = Some(format!("Не удалось сохранить настройку Discord RPC: {error}"));
                return iced::Task::none();
            }
            return discord_rpc_task(enabled);
        }
        Message::DiscordRpcUpdated(result) => {
            match result {
                Ok(status) => {
                    app.discord_rpc_status = status.clone();
                    app.data.settings.discord_rpc_enabled = !status.contains("выключен");
                    if let Err(error) = store::save(&app.data) {
                        app.notice = Some(format!("Не удалось сохранить настройку Discord RPC: {error}"));
                    }
                }
                Err(error) => {
                    // Keep the user's preference enabled. Discord may simply be closed;
                    // the periodic retry will reconnect when its local IPC becomes available.
                    app.discord_rpc_status = format!("Ошибка: {}", error.chars().take(84).collect::<String>());
                    app.discord_diagnostics = crate::discord::diagnostics();
                    app.notice = Some(error);
                }
            }
        }
        Message::ToggleAnimations(enabled) => {
            app.data.settings.animations_enabled = enabled;
            if !enabled {
                app.page_transition_alpha = 0.0;
            }
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Не удалось сохранить настройку анимаций: {error}"))
                .or_else(|| Some(if enabled {
                    "Анимации интерфейса включены. На вкладке модов фоновые эффекты при этом не обновляются постоянно.".to_owned()
                } else {
                    "Анимации отключены; интерфейс использует статичные состояния.".to_owned()
                }));
        }
        Message::ToggleHoverSounds(enabled) => {
            app.data.settings.hover_sounds_enabled = enabled;
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Не удалось сохранить звуки наведения: {error}"))
                .or_else(|| Some(if enabled { "Звук наведения включён.".to_owned() } else { "Звук наведения выключен.".to_owned() }));
        }
        Message::ToggleMinimizeToTray(enabled) => {
            app.data.settings.minimize_to_tray_on_launch = enabled;
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Не удалось сохранить настройку сворачивания в трей: {error}"))
                .or_else(|| Some(if enabled {
                    "При запуске игры лаунчер будет сворачиваться в системный трей.".to_owned()
                } else {
                    "Автоматическое сворачивание в трей отключено.".to_owned()
                }));
        }
        Message::ToggleInstanceMinimizeToTray(enabled) => {
            app.instance_settings.minimize_to_tray_on_launch = enabled;
        }
        Message::ToggleUpdateNotes(enabled) => {
            app.data.settings.show_update_notes = enabled;
            app.notice = store::save(&app.data).err()
                .map(|error| format!("Не удалось сохранить настройку журнала изменений: {error}"))
                .or_else(|| Some("Настройка отображения журнала изменений сохранена.".to_owned()));
        }
        Message::CheckUpdates => {
            app.updates_busy = true;
            app.updates_error = None;
            return iced::Task::perform(updates::fetch_recent_changes(), Message::UpdatesLoaded);
        }
        Message::UpdatesLoaded(result) => {
            app.updates_busy = false;
            match result {
                Ok(entries) => {
                    app.update_available = updates::update_available(&entries);
                    app.updates = entries;
                    app.updates_error = None;
                }
                Err(error) => app.updates_error = Some(error),
            }
        }
        Message::OpenGithubReleases => {
            app.notice = Some(match webbrowser::open("https://github.com/q933598-ai/GlowstoneCL/releases") {
                Ok(()) => "Открываю GitHub Releases. Если бинарного релиза нет, новую сборку пока нужно скачать/собрать вручную: автоматическая замена исполняемого файла ещё не реализована.".to_owned(),
                Err(error) => format!("Не удалось открыть страницу релизов: {error}"),
            });
        }
        Message::OpenUpdate(url) => {
            app.notice = Some(match webbrowser::open(&url) {
                Ok(()) => "Открываю изменение на GitHub.".to_owned(),
                Err(error) => format!("Не удалось открыть GitHub: {error}"),
            });
        }
        Message::WardrobeAnimationTick => {
            if app.page == Page::Capes && !app.cape_preview_frames.is_empty() {
                let elapsed = app.cape_preview_frames
                    .get(app.cape_preview_frame_index)
                    .map(|frame| f32::from(frame.duration_ms) / 1000.0)
                    .unwrap_or(0.11);
                app.wardrobe_walk_phase = (app.wardrobe_walk_phase + elapsed * 1.8)
                    .rem_euclid(std::f32::consts::TAU);
                app.cape_preview_angle = (app.cape_preview_angle + elapsed * 0.35)
                    .rem_euclid(std::f32::consts::TAU);
                if app.cape_preview_frames.len() > 1 {
                    app.cape_preview_frame_index = (app.cape_preview_frame_index + 1)
                        % app.cape_preview_frames.len();
                }
            } else {
                app.wardrobe_walk_phase = (app.wardrobe_walk_phase + 0.24)
                    .rem_euclid(std::f32::consts::TAU);
            }
        }
        Message::UiAnimationTick => {
            app.page_transition_alpha = (app.page_transition_alpha - 0.03).max(0.0);
        }
        Message::HoverButton => {
            if app.data.settings.hover_sounds_enabled {
                play_hover_sound();
            }
        }
        Message::PollTray => {
            if crate::tray::poll_restore_request() {
                return update(app, Message::RestoreFromTray);
            }
        }
        Message::RestoreFromTray => {
            return iced::window::oldest().then(|window_id| {
                match window_id {
                    Some(window_id) => iced::window::set_mode(window_id, iced::window::Mode::Windowed),
                    None => iced::Task::none(),
                }
            });
        }
        Message::OpenRepository => {
            app.notice = Some(match webbrowser::open("https://github.com/q933598-ai/GlowstoneCL") {
                Ok(()) => "Открываю репозиторий GlowstoneCL на GitHub.".to_owned(),
                Err(error) => format!("Не удалось открыть GitHub: {error}"),
            });
        }
        Message::OpenDiscordDeveloperPortal => {
            app.notice = Some(match webbrowser::open("https://discord.com/developers/applications") {
                Ok(()) => "Открываю Discord Developer Portal для управления общим приложением GlowstoneCL.".to_owned(),
                Err(error) => format!("Не удалось открыть Discord Developer Portal: {error}"),
            });
        }
        Message::SocialServerChanged(value) => app.social_server_input = value,
        Message::SocialConnect => {
            let server = app.social_server_input.trim().to_owned();
            if server.is_empty() {
                app.notice = Some("Укажи адрес сервера друзей.".to_owned());
                return iced::Task::none();
            }
            app.data.settings.social_server_url = server;
            if let Err(error) = store::save(&app.data) {
                app.notice = Some(format!("Не удалось сохранить адрес сервера: {error}"));
                return iced::Task::none();
            }
            return social_connect_task(app);
        }
        Message::SocialSearchChanged(value) => app.social_search_query = value,
        Message::CopySocialCode => {
            if let Some(user) = app.social_user.as_ref() {
                return iced::clipboard::write::<Message>(user.username.clone());
            }
        }
        Message::SocialAuthFinished(profile_id, result) => {
            if app.data.settings.selected_account_id.as_deref() != Some(profile_id.as_str()) {
                return iced::Task::none();
            }
            match result {
                Ok((client, user)) => return complete_social_session(app, profile_id, client, user),
                Err(error) => {
                    app.social_busy = false;
                    app.social_client = None;
                    app.social_user = None;
                    app.social_profile_id = None;
                    app.notice = Some(error);
                }
            }
        }
        Message::SocialDashboardLoaded(result) => {
            app.social_busy = false;
            match result {
                Ok(dashboard) => {
                    app.social_user = Some(dashboard.me);
                    app.social_friends = dashboard.friends;
                    app.social_requests = dashboard.requests;
                    app.social_invites = dashboard.invites;
                    app.notice = None;
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SocialSearch => {
            let Some(client) = app.social_client.clone() else {
                app.notice = Some("Сначала подключи выбранный Minecraft-профиль.".to_owned());
                return iced::Task::none();
            };
            let query = app.social_search_query.trim().to_owned();
            if query.len() != 16 {
                app.notice = Some("Вставь полный 16-символьный код друга.".to_owned());
                return iced::Task::none();
            }
            app.social_busy = true;
            return iced::Task::perform(
                async move { client.search_users(&query).await },
                Message::SocialSearchLoaded,
            );
        }
        Message::SocialSearchLoaded(result) => {
            app.social_busy = false;
            match result {
                Ok(users) => {
                    app.social_search_results = users;
                    app.notice = Some(format!("Найдено игроков: {}", app.social_search_results.len()));
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SocialSendRequest(username) => {
            let Some(client) = app.social_client.clone() else { return iced::Task::none(); };
            return iced::Task::perform(
                async move { client.send_friend_request(&username).await },
                Message::SocialRequestSent,
            );
        }
        Message::SocialRequestSent(result) => {
            match result {
                Ok(request) => {
                    app.notice = Some(if request.incoming {
                        format!("У тебя уже есть входящая заявка от @{} — прими её в списке.", request.from.username)
                    } else {
                        format!("Заявка отправлена игроку @{}.", request.to.username)
                    });
                    if let Some(client) = app.social_client.clone() {
                        let dashboard_client = client.clone();
                        return iced::Task::perform(
                            async move { dashboard_client.dashboard().await },
                            Message::SocialDashboardLoaded,
                        );
                    }
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SocialRunAction(action) => {
            if let Some(client) = app.social_client.clone() {
                return social_action_task(client, action);
            }
        }
        Message::SocialActionFinished(action, result) => {
            match result {
                Ok(()) => {
                    app.notice = Some(match action {
                        SocialAction::AcceptRequest(_) => "Заявка принята. Вы теперь друзья.".to_owned(),
                        SocialAction::RejectRequest(_) => "Заявка отклонена.".to_owned(),
                        SocialAction::RemoveFriend(_) => "Игрок удалён из друзей.".to_owned(),
                        SocialAction::BlockUser(_) => "Игрок заблокирован.".to_owned(),
                    });
                    if let Some(client) = app.social_client.clone() {
                        let dashboard_client = client.clone();
                        return iced::Task::perform(
                            async move { dashboard_client.dashboard().await },
                            Message::SocialDashboardLoaded,
                        );
                    }
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SocialInviteFriend(friend_id) => {
            let Some(client) = app.social_client.clone() else { return iced::Task::none(); };
            let selected_id = app.data.settings.selected_instance_id.as_deref();
            let instance = selected_id
                .and_then(|id| app.data.instances.iter().find(|instance| instance.id.0 == id))
                .or_else(|| app.data.instances.last());
            let Some(instance) = instance else {
                app.notice = Some("Сначала создай сборку Minecraft, чтобы отправить приглашение.".to_owned());
                return iced::Task::none();
            };
            let version = instance.game_version.clone();
            let label = instance.name.clone();
            return iced::Task::perform(
                async move { client.send_invite(&friend_id, &version, &label).await },
                Message::SocialInviteCreated,
            );
        }
        Message::SocialInviteCreated(result) => {
            match result {
                Ok(invite) => app.notice = Some(format!("Приглашение отправлено игроку @{} (действует 5 минут).", invite.to.username)),
                Err(error) => app.notice = Some(error),
            }
            if let Some(client) = app.social_client.clone() {
                return iced::Task::perform(
                    async move { client.dashboard().await },
                    Message::SocialDashboardLoaded,
                );
            }
        }
        Message::SocialRunInviteAction(action) => {
            if let Some(client) = app.social_client.clone() {
                return social_invite_action_task(client, action);
            }
        }
        Message::SocialInviteActionFinished(action, result) => {
            match result {
                Ok(()) => {
                    app.notice = Some(match action {
                        SocialInviteAction::Accept(_) => "Приглашение принято. P2P-подключение будет отдельным этапом.".to_owned(),
                        SocialInviteAction::Decline(_) => "Приглашение отклонено.".to_owned(),
                        SocialInviteAction::Revoke(_) => "Приглашение отозвано.".to_owned(),
                    });
                    if let Some(client) = app.social_client.clone() {
                        let dashboard_client = client.clone();
                        return iced::Task::perform(
                            async move { dashboard_client.dashboard().await },
                            Message::SocialDashboardLoaded,
                        );
                    }
                }
                Err(error) => app.notice = Some(error),
            }
        }
        Message::SocialSetStatus(status) => {
            if !matches!(status.as_str(), "online" | "busy" | "invisible") { return iced::Task::none(); }
            app.social_status = status.clone();
            app.data.settings.social_presence_status = status.clone();
            let _ = store::save(&app.data);
            if let Some(client) = app.social_client.clone() {
                let visibility = app.social_visibility.clone();
                return iced::Task::perform(
                    async move {
                        client.set_presence(&status, Some("GlowstoneCL"), None, None, &visibility).await
                    },
                    Message::SocialPresenceFinished,
                );
            }
        }
        Message::SocialSetVisibility(visibility) => {
            if !matches!(visibility.as_str(), "friends" | "nobody") { return iced::Task::none(); }
            app.social_visibility = visibility.clone();
            app.data.settings.social_presence_visibility = visibility.clone();
            let _ = store::save(&app.data);
            if let Some(client) = app.social_client.clone() {
                let status = app.social_status.clone();
                return iced::Task::perform(
                    async move {
                        client.set_presence(&status, Some("GlowstoneCL"), None, None, &visibility).await
                    },
                    Message::SocialPresenceFinished,
                );
            }
        }
        Message::SocialPresenceFinished(result) => {
            if let Err(error) = result { app.notice = Some(format!("Не удалось обновить присутствие: {error}")); }
        }
        Message::SocialHeartbeat => {
            if let Some(client) = app.social_client.clone() {
                let dashboard_client = client.clone();
                return iced::Task::batch(vec![
                    iced::Task::perform(
                        async move { client.heartbeat().await },
                        Message::SocialHeartbeatFinished,
                    ),
                    iced::Task::perform(
                        async move { dashboard_client.dashboard().await },
                        Message::SocialDashboardLoaded,
                    ),
                ]);
            }
        }
        Message::SocialHeartbeatFinished(result) => {
            if let Err(error) = result {
                if error.contains("вход") || error.contains("HTTP 401") {
                    app.social_client = None;
                    app.social_user = None;
                    app.social_profile_id = None;
                    app.notice = Some("Связь с сервером друзей потеряна. Нажми «Переподключить».".to_owned());
                }
            }
        }
        Message::Info(message) => app.notice = Some(message.to_owned()),
    }

    iced::Task::none()
}

pub fn subscription(app: &App) -> iced::Subscription<Message> {
    let mut subscriptions = Vec::new();
    if app.data.settings.animations_enabled && app.page_transition_alpha > 0.001 {
        subscriptions.push(
            iced::time::every(std::time::Duration::from_millis(16))
                .map(|_| Message::UiAnimationTick),
        );
    }

    if app.data.settings.animations_enabled
        && app.page == Page::Wardrobe
        && app.wardrobe_active_skin_id.is_some()
    {
        subscriptions.push(
            iced::time::every(std::time::Duration::from_millis(110))
                .map(|_| Message::WardrobeAnimationTick),
        );
    } else if app.data.settings.animations_enabled
        && app.page == Page::Capes
        && !app.cape_preview_frames.is_empty()
    {
        let frame_duration = app.cape_preview_frames
            .get(app.cape_preview_frame_index)
            .map(|frame| u64::from(frame.duration_ms))
            .unwrap_or(110)
            .clamp(40, 10_000);
        subscriptions.push(
            iced::time::every(std::time::Duration::from_millis(frame_duration))
                .map(|_| Message::WardrobeAnimationTick),
        );
    }

    // Poll even after a successful handshake: Discord may be closed or restarted
    // while GlowstoneCL is running. set_presence() detects a stale pipe and reconnects.
    if app.data.settings.discord_rpc_enabled && !crate::discord::application_id().is_empty() {
        subscriptions.push(
            iced::time::every(std::time::Duration::from_secs(15))
                .map(|_| Message::RetryDiscordRpc),
        );
    }

    if app.social_client.is_some() {
        subscriptions.push(
            iced::time::every(std::time::Duration::from_secs(25))
                .map(|_| Message::SocialHeartbeat),
        );
    }

    if app.tray_active {
        subscriptions.push(
            iced::time::every(std::time::Duration::from_millis(350))
                .map(|_| Message::PollTray),
        );
    }

    if app.launch_console_open {
        subscriptions.push(
            iced::time::every(std::time::Duration::from_millis(250))
                .map(|_| Message::RefreshLaunchLog),
        );
    } else if app.launch_busy.is_some() {
        subscriptions.push(
            iced::time::every(std::time::Duration::from_secs(1))
                .map(|_| Message::RefreshRecentPlays),
        );
    }

    iced::Subscription::batch(subscriptions)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let page_body: Element<'_, Message> = if matches!(app.page, Page::Catalog | Page::ResourcePacks | Page::InstanceDetails | Page::InstanceSettings | Page::Social) {
        scrollable(main_content(app))
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
    } else {
        row![
            scrollable(main_content(app))
                .height(Length::Fill)
                .width(Length::Fill),
            scrollable(right_rail(app))
                .height(Length::Fill)
                .width(Length::Fixed(258.0)),
        ]
        .spacing(14)
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    };
    let content = row![
        sidebar(app),
        column![
            top_bar(app),
            page_body,
        ]
        .spacing(14)
        .height(Length::Fill)
        .width(Length::Fill),
    ]
    .spacing(14)
    .height(Length::Fill);

    let backdrop: Element<'_, Message> = if let Some(background) = &app.background {
        stack![
            image::Image::new(background.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover),
            canvas(GlowOverlay { phase: app.animation_phase })
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .into()
    } else {
        canvas(GlowBackdrop { phase: app.animation_phase })
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };
    let image_tint: Element<'_, Message> = container(
        Space::new().width(Length::Fill).height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Color::from_rgba(0.025, 0.03, 0.045, 0.58).into()),
        ..Default::default()
    })
    .into();

    let transition_overlay: Element<'_, Message> = container(
        Space::new().width(Length::Fill).height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Color::from_rgba(BG.r, BG.g, BG.b, app.page_transition_alpha).into()),
        ..Default::default()
    })
    .into();

    let base: Element<'_, Message> = stack![
        backdrop,
        image_tint,
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(12),
        transition_overlay,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .clip(true)
    .into();

    let with_creator: Element<'_, Message> = if app.show_instance_creator {
        stack![base, instance_creator_modal(app)]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        base
    };

    if app.launch_console_open {
        stack![with_creator, launch_debug_window(app)]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        with_creator
    }
}

#[derive(Debug, Clone, Copy)]
struct GlowBackdrop {
    phase: f32,
}

impl<Message> canvas::Program<Message> for GlowBackdrop {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let background = canvas::Path::rectangle(iced::Point::ORIGIN, bounds.size());
        frame.fill(&background, BG);
        let drift = self.phase.sin();
        let orbit = self.phase.cos();
        draw_glow(
            &mut frame,
            iced::Point::new(bounds.width * (0.72 + drift * 0.035), bounds.height * (0.12 + orbit * 0.025)),
            440.0,
            Color::from_rgb8(45, 49, 57),
        );
        draw_glow(
            &mut frame,
            iced::Point::new(bounds.width * (0.42 + orbit * 0.04), bounds.height * (0.95 - drift * 0.025)),
            360.0,
            Color::from_rgb8(38, 42, 50),
        );
        draw_glow(
            &mut frame,
            iced::Point::new(bounds.width * (0.98 - drift * 0.03), bounds.height * (0.72 + orbit * 0.03)),
            280.0,
            Color::from_rgb8(48, 43, 37),
        );
        vec![frame.into_geometry()]
    }
}

#[derive(Debug, Clone, Copy)]
struct GlowOverlay {
    phase: f32,
}

impl<Message> canvas::Program<Message> for GlowOverlay {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let pulse = self.phase.sin();
        let orbit = self.phase.cos();
        draw_glow(
            &mut frame,
            iced::Point::new(bounds.width * (0.20 + pulse * 0.025), bounds.height * (0.28 + orbit * 0.035)),
            310.0,
            Color::from_rgb8(226, 164, 91),
        );
        draw_glow(
            &mut frame,
            iced::Point::new(bounds.width * (0.88 - orbit * 0.025), bounds.height * (0.78 - pulse * 0.03)),
            360.0,
            Color::from_rgb8(45, 49, 57),
        );
        vec![frame.into_geometry()]
    }
}

fn draw_glow(frame: &mut canvas::Frame, center: iced::Point, radius: f32, color: Color) {
    for layer in 0..12 {
        let amount = layer as f32 / 11.0;
        let current_radius = radius * (1.0 - amount * 0.94);
        let alpha = 0.001 + (1.0 - amount).powf(2.0) * 0.008;
        let circle = canvas::Path::circle(center, current_radius);
        frame.fill(&circle, Color::from_rgba(color.r, color.g, color.b, alpha));
    }
}

fn instance_avatar(instance: &GameInstance, size: f32) -> Element<'static, Message> {
    if let Ok(directory) = store::instance_directory(&instance.id.0) {
        for extension in ["png", "jpg", "jpeg", "webp"] {
            let path = directory.join(format!("avatar.{extension}"));
            if path.is_file() {
                return image::Image::new(image::Handle::from_path(path))
                    .width(Length::Fixed(size))
                    .height(Length::Fixed(size))
                    .content_fit(ContentFit::Cover)
                    .border_radius((size * 0.22).max(5.0))
                    .into();
            }
        }
    }

    let accent = match instance.loader {
        LoaderKind::Vanilla => GREEN,
        LoaderKind::Fabric => Color::from_rgb8(135, 190, 118),
        LoaderKind::Forge => Color::from_rgb8(205, 115, 93),
        LoaderKind::NeoForge => ORANGE,
        LoaderKind::Quilt => PURPLE,
        LoaderKind::HorizonContent | LoaderKind::HorizonNative => CYAN,
    };
    container(icon(loader_icon(instance.loader), accent, size * 0.48))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| glass_style(PANEL_LIGHT, EDGE))
        .into()
}

fn sidebar(app: &App) -> Element<'_, Message> {
    let english = app.data.settings.language == "en";
    let brand = container(
        row![
            container(icon("glowstone", ORANGE, 25.0))
                .width(48)
                .height(48)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT)),
            column![
                text("GlowstoneCL").size(16).color(TEXT),
                text("UNIVERSAL LAUNCHER").size(8).color(CYAN),
            ]
            .spacing(2),
        ]
        .align_y(Alignment::Center)
        .spacing(10),
    )
    .padding(12)
    .width(Length::Fill)
    .style(|_| glass_style(Color::from_rgba(0.10, 0.12, 0.15, 0.92), EDGE));

    let library = column![
        section_label(if english { "LIBRARY" } else { "БИБЛИОТЕКА" }),
        nav_button("home", if english { "Home" } else { "Главная" }, Page::Home, app.page),
        nav_button("instances", if english { "Instances" } else { "Мои сборки" }, Page::Instances, app.page),
        nav_button("users", if english { "Glowstone Social" } else { "Glowstone Social" }, Page::Social, app.page),
    ]
    .spacing(6);

    let mut profile_entries = column![].spacing(5);
    for instance in &app.data.instances {
        let id = instance.id.0.clone();
        let selected = app.data.settings.selected_instance_id.as_deref() == Some(id.as_str())
            && app.page == Page::InstanceDetails;
        let name = instance.name.clone();
        let row_control = button(
            row![
                instance_avatar(instance, 30.0),
                column![
                    text(name).size(9).color(if selected { TEXT } else { MUTED }),
                    text(format!("{} · {}", instance.game_version, loader_label(instance.loader)))
                        .size(7).color(SUBTLE),
                ]
                .spacing(2)
                .width(Length::Fill),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        )
        .on_press(Message::OpenInstanceDetails(id.clone()))
        .width(Length::Fill)
        .padding(6)
        .style(move |theme, status| {
            let mut style = button::text(theme, status);
            style.background = Some(if selected { CYAN_DARK } else if matches!(status, button::Status::Hovered) { PANEL_LIGHT } else { Color::TRANSPARENT }.into());
            style.text_color = if selected { TEXT } else { MUTED };
            style.border = Border::default().rounded(10).width(1).color(if selected { EDGE_BRIGHT } else { Color::TRANSPARENT });
            style
        });
        profile_entries = profile_entries.push(
            mouse_area(row_control).on_enter(Message::OpenInstanceDetails(id))
        );
    }
    let profile_content: Element<'_, Message> = if app.data.instances.is_empty() {
        text(if english { "No profiles yet" } else { "Пока нет сборок" })
            .size(8)
            .color(SUBTLE)
            .into()
    } else {
        scrollable(profile_entries).height(Length::Fixed(184.0)).into()
    };
    let builds = column![
        section_label(if english { "PROFILES" } else { "СБОРКИ" }),
        profile_content,
        nav_button("layers", if english { "All profiles" } else { "Все сборки" }, Page::Instances, app.page),
    ]
    .spacing(5);

    let discover = column![
        section_label(if english { "DISCOVER" } else { "ОТКРЫТЬ" }),
        nav_button("puzzle", if english { "Mods" } else { "Моды" }, Page::Catalog, app.page),
        nav_button("package", if english { "Modpacks" } else { "Модпаки" }, Page::Modpacks, app.page),
        nav_button("image", if english { "Resource packs" } else { "Ресурс-паки" }, Page::ResourcePacks, app.page),
    ]
    .spacing(6);

    let system = column![
        section_label(if english { "SYSTEM" } else { "СИСТЕМА" }),
        nav_button("download", if english { "Downloads" } else { "Загрузки" }, Page::Downloads, app.page),
        nav_button("user", if english { "Accounts" } else { "Аккаунты" }, Page::Accounts, app.page),
        nav_button("shirt", if english { "Wardrobe" } else { "Гардероб" }, Page::Wardrobe, app.page),
        nav_button("flag", if english { "Capes" } else { "Плащи" }, Page::Capes, app.page),
        nav_button("newspaper", if english { "Updates" } else { "Новости и обновления" }, Page::News, app.page),
        nav_button("settings", if english { "Settings" } else { "Настройки" }, Page::Settings, app.page),
    ]
    .spacing(6);

    let platforms = column![
        section_label(if english { "PLATFORMS" } else { "ПЛАТФОРМЫ" }),
        platform_nav("minecraft", "Minecraft Java", PlatformChoice::Java, app.platform),
        platform_nav("horizon", "Minecraft Horizon", PlatformChoice::Horizon, app.platform),
        platform_nav("user", "Horizon Offline", PlatformChoice::HorizonOffline, app.platform),
    ]
    .spacing(6);

    let selected_account = app.data.settings.selected_account_id.as_ref()
        .and_then(|id| app.data.accounts.iter().find(|account| &account.id == id));
    let current_account = selected_account
        .map(|account| account.name.as_str())
        .unwrap_or(if english { "Guest" } else { "Гость" });
    let profile_subtitle = if selected_account.is_some() {
        if english { "Active account" } else { "Активный аккаунт" }
    } else if app.data.accounts.is_empty() {
        if english { "Not signed in" } else { "Не авторизован" }
    } else if english {
        "Choose account"
    } else {
        "Выбери аккаунт"
    };

    let profile = button(
        row![
            account_avatar(selected_account),
            column![
                text(current_account.to_owned()).size(10).color(TEXT),
                row![
                    icon("check", if app.data.accounts.is_empty() { SUBTLE } else { GREEN }, 10.0),
                    text(profile_subtitle).size(9).color(MUTED),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            ]
            .spacing(3),
            Space::new().width(Length::Fill),
            icon("chevron-down", MUTED, 14.0),
        ]
        .align_y(Alignment::Center)
        .spacing(9),
    )
    .padding(10)
    .width(Length::Fill)
    .style(|theme, status| {
        let mut style = button::text(theme, status);
        style.background = Some(PANEL_LIGHT.into());
        style.text_color = TEXT;
        style.border = Border::default().rounded(12).width(1).color(EDGE);
        style
    })
    .on_press(Message::Navigate(Page::Accounts));

    container(
        column![
            brand,
            Space::new().height(23),
            library,
            Space::new().height(9),
            builds,
            Space::new().height(12),
            discover,
            Space::new().height(14),
            system,
            Space::new().height(14),
            rule::horizontal(1).style(|_| rule::Style {
                color: DIVIDER,
                radius: iced::border::Radius::default(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),
            Space::new().height(8),
            platforms,
            Space::new().height(Length::Fill),
            button(
                row![
                    icon(
                        if app.update_available { "download" } else { "refresh-cw" },
                        if app.update_available { GREEN } else { CYAN },
                        15.0,
                    ),
                    text(
                        if app.updates_busy {
                            "Проверка…"
                        } else if app.update_available {
                            "Обновить"
                        } else {
                            "Проверить обновления"
                        }
                    )
                    .size(8)
                    .color(TEXT),
                ].spacing(8).align_y(Alignment::Center),
            )
            .on_press(if app.update_available {
                Message::OpenGithubReleases
            } else {
                Message::CheckUpdates
            })
            .padding([10, 9])
            .width(Length::Fill)
            .style(|theme, status| {
                let mut style = button::secondary(theme, status);
                style.background = Some(if app.update_available { CYAN_DARK } else { PANEL_LIGHT }.into());
                style.text_color = TEXT;
                style.border = Border::default().rounded(12).width(1)
                    .color(if app.update_available { EDGE_BRIGHT } else { EDGE });
                style
            }),
            Space::new().height(7),
            profile,
        ]
        .spacing(0)
        .height(Length::Fill),
    )
    .width(Length::Fixed(174.0))
    .height(Length::Fill)
    .padding(12)
    .style(|_| glass_style(SIDEBAR, EDGE))
    .into()
}

fn account_avatar(account: Option<&AccountProfile>) -> Element<'static, Message> {
    if let Some(account) = account {
        if let Ok(Some((path, _))) = store::active_skin_file(&account.uuid) {
            return image::Image::new(image::Handle::from_path(path))
                .crop(Rectangle::<u32> { x: 8, y: 8, width: 8, height: 8 })
                .width(Length::Fixed(38.0))
                .height(Length::Fixed(38.0))
                .content_fit(ContentFit::Cover)
                .border_radius(10.0)
                .into();
        }
        let initial = account.name.chars().next()
            .unwrap_or('G')
            .to_uppercase()
            .to_string();
        return container(text(initial).size(17).color(CYAN))
            .width(38)
            .height(38)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
            .into();
    }
    container(icon("user", SUBTLE, 18.0))
        .width(38)
        .height(38)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_| glass_style(CYAN_DARK, EDGE))
        .into()
}

fn section_label(label: &'static str) -> Element<'static, Message> {
    container(text(label).size(9).color(SUBTLE))
        .padding([5, 10])
        .into()
}

fn nav_button(
    icon_name: &'static str,
    label: &'static str,
    page: Page,
    current: Page,
) -> Element<'static, Message> {
    let active = page == current;
    let background = if active {
        Color::from_rgba(0.34, 0.28, 0.18, 0.78)
    } else {
        Color::TRANSPARENT
    };
    let edge = if active { EDGE_BRIGHT } else { Color::TRANSPARENT };
    let foreground = if active { TEXT } else { MUTED };
    let icon_color = if active { CYAN } else { SUBTLE };

    button(
        row![
            icon(icon_name, icon_color, 17.0),
            text(label).size(11).color(foreground),
        ]
        .spacing(13)
        .align_y(Alignment::Center),
    )
    .on_press(Message::Navigate(page))
    .width(Length::Fill)
    .padding([10, 12])
    .style(move |theme, status| {
        let mut style = button::text(theme, status);
        style.background = Some(background.into());
        style.text_color = foreground;
        style.border = Border::default().rounded(11).width(1).color(edge);
        style
    })
    .into()
}

fn platform_nav(
    icon_name: &'static str,
    label: &'static str,
    platform: PlatformChoice,
    current: PlatformChoice,
) -> Element<'static, Message> {
    let active = platform == current;
    let foreground = if active { TEXT } else { MUTED };
    let accent = if platform == PlatformChoice::Java { GREEN } else { ORANGE };

    button(
        row![
            icon(icon_name, accent, 17.0),
            text(label).size(10).color(foreground),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .on_press(Message::SelectPlatform(platform))
    .width(Length::Fill)
    .padding([8, 10])
    .style(move |theme, status| {
        let mut style = button::text(theme, status);
        style.background = Some(
            if active {
                Color::from_rgba(0.20, 0.24, 0.30, 0.88)
            } else {
                Color::TRANSPARENT
            }
            .into(),
        );
        style.text_color = foreground;
        style.border = Border::default().rounded(9);
        style
    })
    .into()
}

fn top_bar(app: &App) -> Element<'_, Message> {
    let search = container(
        row![
            icon("search", MUTED, 18.0),
            text_input("Поиск по сборкам, модам и модпакам...", &app.search)
                .on_input(Message::SearchChanged)
                .on_submit(Message::SearchMods)
                .size(12)
                .padding([10, 8])
                .width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([2, 14])
    .width(Length::Fill)
    .style(|_| glass_style(Color::from_rgba(0.11, 0.13, 0.17, 0.90), EDGE));

    row![
        search,
        round_action("github", Message::OpenRepository),
        round_action("puzzle", Message::Navigate(Page::Catalog)),
        round_action("settings", Message::Navigate(Page::Settings)),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .padding([3, 2])
    .into()
}

fn round_action(icon_name: &'static str, message: Message) -> Element<'static, Message> {
    button(icon(icon_name, TEXT, 16.0))
        .on_press(message)
        .width(40)
        .height(40)
        .style(|theme, status| {
            let mut style = button::secondary(theme, status);
            style.background = Some(PANEL_LIGHT.into());
            style.text_color = TEXT;
            style.border = Border::default().rounded(20).width(1).color(EDGE);
            style
        })
        .into()
}


fn social_connect_task(app: &mut App) -> iced::Task<Message> {
    if app.social_busy {
        return iced::Task::none();
    }
    let Some(profile) = app.data.settings.selected_account_id.as_deref()
        .and_then(|id| app.data.accounts.iter().find(|account| account.id == id))
        .cloned()
    else {
        app.social_client = None;
        app.social_user = None;
        app.social_profile_id = None;
        app.notice = Some("Сначала выбери Minecraft-аккаунт в разделе «Аккаунты».".to_owned());
        return iced::Task::none();
    };
    let server = app.social_server_input.trim().to_owned();
    if server.is_empty() {
        app.notice = Some("Укажи адрес сервера друзей, чтобы подключить выбранный профиль.".to_owned());
        return iced::Task::none();
    }
    let profile_id = profile.id.clone();
    app.social_busy = true;
    app.social_client = None;
    app.social_user = None;
    app.social_profile_id = None;
    app.social_friends.clear();
    app.social_requests.clear();
    app.social_invites.clear();
    iced::Task::perform(
        async move { social::SocialClient::connect_profile(&server, &profile).await },
        move |result| Message::SocialAuthFinished(profile_id, result),
    )
}

fn complete_social_session(
    app: &mut App,
    profile_id: String,
    client: social::SocialClient,
    user: social::SocialUser,
) -> iced::Task<Message> {
    let server = client.server_url().to_owned();
    app.data.settings.social_server_url = server.clone();
    app.social_server_input = server;
    app.social_profile_id = Some(profile_id);
    app.social_client = Some(client.clone());
    app.social_user = Some(user.clone());
    app.social_busy = false;
    let save_result = store::save(&app.data);
    app.notice = Some(match save_result {
        Ok(()) => format!("Профиль {} подключён к друзьям.", user.display_name),
        Err(error) => format!("Профиль подключён, но настройки не сохранены: {error}"),
    });
    let status = app.social_status.clone();
    let visibility = app.social_visibility.clone();
    let dashboard_client = client.clone();
    iced::Task::batch(vec![
        iced::Task::perform(
            async move { dashboard_client.dashboard().await },
            Message::SocialDashboardLoaded,
        ),
        iced::Task::perform(
            async move {
                client.set_presence(&status, Some("GlowstoneCL"), None, None, &visibility).await
            },
            Message::SocialPresenceFinished,
        ),
    ])
}

fn social_action_task(
    client: social::SocialClient,
    action: SocialAction,
) -> iced::Task<Message> {
    let action_for_task = action.clone();
    iced::Task::perform(
        async move {
            match action_for_task {
                SocialAction::AcceptRequest(id) => client.accept_friend_request(&id).await,
                SocialAction::RejectRequest(id) => client.reject_friend_request(&id).await,
                SocialAction::RemoveFriend(id) => client.remove_friend(&id).await,
                SocialAction::BlockUser(id) => client.block_user(&id).await,
            }
        },
        move |result| Message::SocialActionFinished(action, result),
    )
}

fn social_invite_action_task(
    client: social::SocialClient,
    action: SocialInviteAction,
) -> iced::Task<Message> {
    let action_for_task = action.clone();
    iced::Task::perform(
        async move {
            match action_for_task {
                SocialInviteAction::Accept(id) => client.accept_invite(&id).await,
                SocialInviteAction::Decline(id) => client.decline_invite(&id).await,
                SocialInviteAction::Revoke(id) => client.revoke_invite(&id).await,
            }
        },
        move |result| Message::SocialInviteActionFinished(action, result),
    )
}

fn main_content(app: &App) -> Element<'_, Message> {
    match app.page {
        Page::Home => home_page(app),
        Page::Instances => instances_page(app),
        Page::InstanceDetails => instance_details_page(app),
        Page::ResourcePacks => resourcepacks_page(app),
        Page::Accounts => accounts_page(app),
        Page::Wardrobe => wardrobe_page(app),
        Page::Capes => capes_page(app),
        Page::Settings => settings_page(app),
        Page::InstanceSettings => instance_settings_page(app),
        Page::Catalog => catalog_page(app),
        Page::Modpacks => modpacks_page(app),
        Page::Downloads => downloads_page(app),
        Page::News => news_page(app),
        Page::Social => social_page(app),
    }
}

fn instance_details_page(app: &App) -> Element<'_, Message> {
    let Some(instance_id) = app.data.settings.selected_instance_id.as_deref() else {
        return column![
            section_header("МОИ СБОРКИ", "Выбери сборку слева или создай новую."),
            primary_button("Все сборки", Message::Navigate(Page::Instances)),
            primary_button("Создать сборку", Message::OpenCreateInstance),
        ]
        .spacing(12)
        .into();
    };
    let Some(instance) = app.data.instances.iter().find(|item| item.id.0 == instance_id) else {
        return column![
            section_header("СБОРКА НЕ НАЙДЕНА", "Профиль больше не существует."),
            primary_button("Вернуться к сборкам", Message::Navigate(Page::Instances)),
        ]
        .spacing(12)
        .into();
    };

    let id = instance.id.0.clone();
    let platform = match instance.platform {
        GamePlatform::Java => "Minecraft Java",
        GamePlatform::Horizon => "Minecraft Horizon",
        GamePlatform::HorizonOffline => "Horizon Offline",
    };
    let state = match instance.state {
        InstanceState::NotInstalled => "Не установлена",
        InstanceState::Ready => "Готова к запуску",
        InstanceState::Broken => "Требует проверки",
        InstanceState::Updating => "Обновляется",
    };
    let custom_avatar = store::instance_directory(&id).ok().is_some_and(|directory| {
        ["png", "jpg", "jpeg", "webp"].iter().any(|extension| {
            directory.join(format!("avatar.{extension}")).is_file()
        })
    });
    let description = if instance.description.trim().is_empty() {
        "Добавь описание в настройках сборки.".to_owned()
    } else {
        instance.description.clone()
    };
    let loader = format!("{} · Minecraft {}", loader_label(instance.loader), instance.game_version);
    let mods_action: Element<'static, Message> = if supports_mod_catalog(instance) {
        quiet_button("Открыть моды", Message::OpenInstanceMods(id.clone()))
    } else {
        status_chip("МОДЫ НЕДОСТУПНЫ", PANEL_LIGHT, MUTED)
    };
    let resource_packs_action: Element<'static, Message> = if instance.platform == GamePlatform::Java {
        quiet_button("Ресурс-паки", Message::OpenResourcePacks(id.clone()))
    } else {
        status_chip("JAVA ONLY", PANEL_LIGHT, MUTED)
    };

    column![
        row![
            quiet_button("← Все сборки", Message::Navigate(Page::Instances)),
            Space::new().width(Length::Fill),
            text("GLOWSTONECL · ПРОФИЛЬ").size(8).color(SUBTLE),
        ]
        .align_y(Alignment::Center),
        container(
            row![
                column![
                    instance_avatar(instance, 112.0),
                    quiet_button("Изменить аватар", Message::PickInstanceAvatar(id.clone())),
                    if custom_avatar {
                        quiet_button("Сбросить аватар", Message::ResetInstanceAvatar(id.clone()))
                    } else {
                        text("Иконка загрузчика установлена автоматически").size(7).color(SUBTLE).into()
                    },
                ]
                .spacing(7)
                .align_x(Alignment::Center),
                column![
                    text(instance.name.clone()).size(24).color(TEXT),
                    text(platform).size(10).color(CYAN),
                    text(loader).size(10).color(MUTED),
                    text(state).size(9).color(SUBTLE),
                    text(description).size(9).color(MUTED),
                    row![
                        status_chip(
                            if instance.client == ClientDistribution::Glowstone { "GLOWSTONE JAVA" } else { "VANILLA CLIENT" },
                            if instance.client == ClientDistribution::Glowstone { CYAN_DARK } else { PANEL_LIGHT },
                            if instance.client == ClientDistribution::Glowstone { CYAN } else { MUTED },
                        ),
                        if instance.loader_version.is_some() {
                            status_chip("ЗАФИКСИРОВАННЫЙ ЗАГРУЗЧИК", PANEL_LIGHT, MUTED)
                        } else {
                            status_chip("АВТОМАТИЧЕСКАЯ ВЕРСИЯ ЗАГРУЗЧИКА", PANEL_LIGHT, MUTED)
                        },
                    ]
                    .spacing(7),
                ]
                .spacing(9)
                .width(Length::Fill),
            ]
            .spacing(20)
            .align_y(Alignment::Center),
        )
        .padding(20)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE_BRIGHT)),
        row![
            primary_button("Играть", Message::LaunchInstance(id.clone())),
            quiet_button("Настройки сборки", Message::OpenInstanceSettings(id.clone())),
            quiet_button("Открыть папку mods", Message::OpenInstanceFolder(id.clone(), "mods".to_owned())),
        ]
        .spacing(8)
        .wrap(),
        preference_panel(
            "СОДЕРЖИМОЕ СБОРКИ",
            "Управляй модами, ресурс-паками и настройками отдельно для этого профиля.",
            column![
                row![
                    icon("puzzle", CYAN, 21.0),
                    column![
                        text("Моды").size(12).color(TEXT),
                        text(if supports_mod_catalog(instance) { "Каталог и установленные моды этой сборки" } else { "У этой сборки нет поддерживаемого каталога модов" }).size(8).color(MUTED),
                    ].spacing(3).width(Length::Fill),
                    mods_action,
                ].align_y(Alignment::Center).spacing(10),
                rule::horizontal(1).style(|_| rule::Style {
                    color: DIVIDER,
                    radius: iced::border::Radius::default(),
                    fill_mode: rule::FillMode::Full,
                    snap: true,
                }),
                row![
                    icon("image", CYAN, 21.0),
                    column![
                        text("Ресурс-паки").size(12).color(TEXT),
                        text("Поиск, загрузка и хранение в папке resourcepacks этого профиля").size(8).color(MUTED),
                    ].spacing(3).width(Length::Fill),
                    resource_packs_action,
                ].align_y(Alignment::Center).spacing(10),
            ].spacing(12).into(),
        ),
        preference_panel(
            "ПАПКИ",
            "Все файлы изолированы внутри выбранной сборки.",
            row![
                quiet_button("Открыть resourcepacks", Message::OpenInstanceFolder(id.clone(), "resourcepacks".to_owned())),
                quiet_button("Открыть saves", Message::OpenInstanceFolder(id.clone(), "saves".to_owned())),
                quiet_button("Настройки", Message::OpenInstanceSettings(id.clone())),
            ]
            .spacing(8)
            .wrap()
            .into(),
        ),
    ]
    .spacing(14)
    .width(Length::Fill)
    .into()
}

fn social_page(app: &App) -> Element<'_, Message> {
    let Some(user) = app.social_user.as_ref() else {
        let selected = app.data.settings.selected_account_id.as_ref()
            .and_then(|id| app.data.accounts.iter().find(|account| &account.id == id));
        let profile_summary = selected
            .map(|account| format!("Профиль: {} · {}", account.name, account.kind.label()))
            .unwrap_or_else(|| "Сначала выбери игровой аккаунт в разделе «Аккаунты».".to_owned());
        return container(
            column![
                row![
                    icon("users", CYAN, 24.0),
                    column![
                        text("Glowstone Social").size(21).color(TEXT),
                        text("Друзья и приглашения прямо из выбранного профиля Minecraft")
                            .size(9).color(MUTED),
                    ].spacing(3),
                ].spacing(12).align_y(Alignment::Center),
                text(profile_summary).size(10).color(TEXT),
                if selected.is_some() {
                    column![
                        text("Сервер друзей").size(9).color(MUTED),
                        text_input("https://адрес-сервера", &app.social_server_input)
                            .on_input(Message::SocialServerChanged).padding(10).size(10),
                        text("Отдельная регистрация и пароль не нужны. Ключ Ed25519 создаётся автоматически и хранится в системном хранилище.")
                            .size(8).color(SUBTLE),
                        primary_button(
                            if app.social_busy { "Подключение…" } else { "Подключить профиль" },
                            Message::SocialConnect,
                        ),
                    ].spacing(8)
                } else {
                    column![
                        primary_button("Выбрать аккаунт", Message::Navigate(Page::Accounts)),
                    ].spacing(8)
                },
                text("Для удалённого сервера требуется HTTPS. HTTP разрешён только для localhost при разработке.")
                    .size(8).color(SUBTLE),
                if let Some(notice) = app.notice.as_ref() {
                    text(notice).size(9).color(CYAN)
                } else {
                    text("").size(1)
                },
            ].spacing(10),
        )
        .padding(22)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into();
    };

    let status_label = match app.social_status.as_str() {
        "busy" => "Не беспокоить",
        "invisible" => "Невидимый",
        _ => "В сети",
    };
    let visibility_label = if app.social_visibility == "nobody" { "Никто" } else { "Только друзья" };

    let header = container(
        row![
            container(icon("user-round", CYAN, 22.0))
                .width(48).height(48).align_x(Alignment::Center).align_y(Alignment::Center)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT)),
            column![
                text(user.display_name.clone()).size(17).color(TEXT),
                text(format!("Код друга: {}", user.username)).size(9).color(CYAN),
                text(format!("Статус: {status_label} · Видимость: {visibility_label}"))
                    .size(8).color(MUTED),
            ].spacing(4),
            Space::new().width(Length::Fill),
            quiet_button("Скопировать код", Message::CopySocialCode),
            quiet_button("Обновить", Message::Navigate(Page::Social)),
            quiet_button("Переподключить", Message::SocialConnect),
        ].spacing(10).align_y(Alignment::Center),
    ).padding(14).width(Length::Fill).style(|_| glass_style(PANEL, EDGE));

    let presence = container(
        column![
            text("Присутствие").size(12).color(TEXT),
            text("Выбери, какой статус увидят друзья. Невидимый скрывает активность.")
                .size(8).color(MUTED),
            row![
                quiet_button("В сети", Message::SocialSetStatus("online".to_owned())),
                quiet_button("Не беспокоить", Message::SocialSetStatus("busy".to_owned())),
                quiet_button("Невидимый", Message::SocialSetStatus("invisible".to_owned())),
            ].spacing(7),
            row![
                text("Кому показывать статус").size(9).color(MUTED),
                quiet_button("Только друзьям", Message::SocialSetVisibility("friends".to_owned())),
                quiet_button("Никому", Message::SocialSetVisibility("nobody".to_owned())),
            ].spacing(7).align_y(Alignment::Center),
        ].spacing(8),
    ).padding(13).width(Length::Fill).style(|_| glass_style(PANEL, EDGE));

    let search = container(
        column![
            text("Добавить друга").size(12).color(TEXT),
            row![
                text_input("Введи код друга", &app.social_search_query)
                    .on_input(Message::SocialSearchChanged)
                    .on_submit(Message::SocialSearch)
                    .padding(9).size(10).width(Length::Fill),
                primary_button("Поиск", Message::SocialSearch),
            ].spacing(8).align_y(Alignment::Center),
        ].spacing(8),
    ).padding(13).width(Length::Fill).style(|_| glass_style(PANEL, EDGE));

    let mut search_results = column![].spacing(7);
    for result in &app.social_search_results {
        let username = result.username.clone();
        search_results = search_results.push(container(
            row![
                column![
                    text(result.display_name.clone()).size(10).color(TEXT),
                    text(format!("Код: {}", result.username)).size(8).color(MUTED),
                ].spacing(3),
                Space::new().width(Length::Fill),
                quiet_button("Добавить", Message::SocialSendRequest(username)),
            ].align_y(Alignment::Center),
        ).padding(9).width(Length::Fill).style(|_| glass_style(PANEL_LIGHT, EDGE)));
    }

    let mut requests = column![
        row![
            text("Заявки в друзья").size(12).color(TEXT),
            Space::new().width(Length::Fill),
            text(format!("{}", app.social_requests.len())).size(9).color(MUTED),
        ].align_y(Alignment::Center),
    ].spacing(8);
    for request in &app.social_requests {
        let incoming = request.incoming;
        let other = if incoming { &request.from } else { &request.to };
        let name = other.display_name.clone();
        let row_content = if incoming {
            row![
                column![
                    text(name).size(9).color(TEXT),
                    text("Хочет добавить тебя в друзья").size(8).color(MUTED),
                ].spacing(3),
                Space::new().width(Length::Fill),
                quiet_button("Принять", Message::SocialRunAction(SocialAction::AcceptRequest(request.id.clone()))),
                quiet_button("Отклонить", Message::SocialRunAction(SocialAction::RejectRequest(request.id.clone()))),
            ].spacing(6).align_y(Alignment::Center)
        } else {
            row![
                column![
                    text(name).size(9).color(TEXT),
                    text("Заявка отправлена").size(8).color(MUTED),
                ].spacing(3),
                Space::new().width(Length::Fill),
            ].align_y(Alignment::Center)
        };
        requests = requests.push(container(row_content).padding(9).width(Length::Fill)
            .style(|_| glass_style(PANEL_LIGHT, EDGE)));
    }
    if app.social_requests.is_empty() {
        requests = requests.push(text("Заявок пока нет.").size(9).color(MUTED));
    }

    let mut friends = column![
        row![
            text("Друзья").size(12).color(TEXT),
            Space::new().width(Length::Fill),
            text(format!("{}", app.social_friends.len())).size(9).color(MUTED),
        ].align_y(Alignment::Center),
    ].spacing(8);
    for friend in &app.social_friends {
        let user_id = friend.user.id.clone();
        let presence = friend.presence.as_ref();
        let state = presence.map(|p| p.status.as_str()).unwrap_or("offline");
        let (state_label, state_color) = match state {
            "busy" => ("Не беспокоить", ORANGE),
            "online" => ("В сети", GREEN),
            _ => ("Не в сети", SUBTLE),
        };
        let activity = presence.and_then(|p| p.activity.as_deref()).unwrap_or("Не играет");
        let instance = presence.and_then(|p| p.instance_label.as_deref());
        let details = if let Some(instance) = instance {
            format!("{activity} · {instance}")
        } else {
            activity.to_owned()
        };
        friends = friends.push(container(
            row![
                container(icon("user-round", state_color, 18.0))
                    .width(38).height(38).align_x(Alignment::Center).align_y(Alignment::Center)
                    .style(move |_| glass_style(Color::from_rgba(state_color.r, state_color.g, state_color.b, 0.14), EDGE)),
                column![
                    text(friend.user.display_name.clone()).size(9).color(TEXT),
                    text(state_label).size(8).color(state_color),
                    text(details).size(8).color(MUTED),
                ].spacing(3),
                Space::new().width(Length::Fill),
                quiet_button("Пригласить в мир", Message::SocialInviteFriend(user_id.clone())),
                quiet_button("Блок", Message::SocialRunAction(SocialAction::BlockUser(user_id.clone()))),
                quiet_button("Удалить", Message::SocialRunAction(SocialAction::RemoveFriend(user_id))),
            ].spacing(7).align_y(Alignment::Center),
        ).padding(9).width(Length::Fill).style(|_| glass_style(PANEL_LIGHT, EDGE)));
    }
    if app.social_friends.is_empty() {
        friends = friends.push(text("Пока нет друзей. Попроси друга отправить тебе свой код и добавь его выше.").size(9).color(MUTED));
    }

    let mut invites = column![
        row![
            text("Игровые приглашения").size(12).color(TEXT),
            Space::new().width(Length::Fill),
            text(format!("{}", app.social_invites.len())).size(9).color(MUTED),
        ].align_y(Alignment::Center),
    ].spacing(8);
    for invite in app.social_invites.iter().take(8) {
        let other = if invite.incoming { &invite.from } else { &invite.to };
        let direction = if invite.incoming { "Приглашает" } else { "Ты пригласил" };
        let invite_state = match invite.state.as_str() {
            "accepted" => "Принято",
            "declined" => "Отклонено",
            _ => "Ожидает ответа",
        };
        let controls = if invite.incoming && invite.state == "pending" {
            row![
                quiet_button("Принять", Message::SocialRunInviteAction(SocialInviteAction::Accept(invite.id.clone()))),
                quiet_button("Отклонить", Message::SocialRunInviteAction(SocialInviteAction::Decline(invite.id.clone()))),
            ].spacing(6)
        } else if !invite.incoming && invite.state == "pending" {
            row![quiet_button("Отозвать", Message::SocialRunInviteAction(SocialInviteAction::Revoke(invite.id.clone())))]
        } else {
            row![text(invite_state).size(8).color(MUTED)]
        };
        invites = invites.push(container(
            row![
                column![
                    text(format!("{direction}: {}", other.display_name)).size(9).color(TEXT),
                    text(format!("{} · Minecraft {}", invite.instance_label, invite.game_version)).size(8).color(MUTED),
                    text(invite_state).size(8).color(CYAN),
                ].spacing(3),
                Space::new().width(Length::Fill),
                controls,
            ].align_y(Alignment::Center),
        ).padding(9).width(Length::Fill).style(|_| glass_style(PANEL_LIGHT, EDGE)));
    }
    if app.social_invites.is_empty() {
        invites = invites.push(text("Приглашений пока нет.").size(9).color(MUTED));
    }

    let note = text("Пока приглашение доставляет уведомление. Прямое подключение к LAN-миру через P2P будет следующим этапом.")
        .size(8).color(SUBTLE);

    let notice: Element<'_, Message> = if let Some(notice) = app.notice.as_ref() {
        container(text(notice.clone()).size(9).color(CYAN))
            .padding(9).width(Length::Fill).style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT)).into()
    } else {
        Space::new().height(0).into()
    };

    column![
        header,
        presence,
        search,
        search_results,
        requests,
        friends,
        invites,
        note,
        notice,
    ].spacing(12).width(Length::Fill).into()
}

fn home_page(app: &App) -> Element<'_, Message> {
    let hero = hero_banner(app);

    let platforms = row![
        platform_card(app.art.clone(), PlatformChoice::Java, app.platform == PlatformChoice::Java),
        platform_card(app.art.clone(), PlatformChoice::Horizon, matches!(app.platform, PlatformChoice::Horizon | PlatformChoice::HorizonOffline)),
    ]
    .spacing(12)
    .width(Length::Fill);

    // Prefer recently launched profiles, then append the rest of the user's library.
    let mut home_instances: Vec<&GameInstance> = Vec::new();
    for recent in &app.recent_plays {
        if let Some(instance) = app.data.instances.iter().find(|item| item.id.0 == recent.instance_id) {
            if !home_instances.iter().any(|existing| existing.id == instance.id) {
                home_instances.push(instance);
            }
        }
    }
    for instance in app.data.instances.iter().rev() {
        if !home_instances.iter().any(|existing| existing.id == instance.id) {
            home_instances.push(instance);
        }
    }
    home_instances.sort_by_key(|instance| !app.data.favorite_instance_ids.iter().any(|id| id == &instance.id.0));

    let mut build_cards = row![].spacing(11).width(Length::Fill);
    for (index, instance) in home_instances.iter().take(4).enumerate() {
        let favorite = app.data.favorite_instance_ids.iter().any(|id| id == &instance.id.0);
        let mod_count = store::installed_mod_count(&instance.id.0, instance.platform);
        build_cards = build_cards.push(pack_card(
            app.art.clone(),
            (**instance).clone(),
            index,
            favorite,
            mod_count,
        ));
    }

    let builds_content: Element<'_, Message> = if app.data.instances.is_empty() {
        container(
            row![
                icon("instances", CYAN, 25.0),
                column![
                    text("Пока нет игровых сборок").size(12).color(TEXT),
                    text("Создай первый профиль Java или Horizon — он появится здесь.")
                        .size(9)
                        .color(MUTED),
                ]
                .spacing(3),
                Space::new().width(Length::Fill),
                tonal_button("Создать", Message::Navigate(Page::Instances)),
            ]
            .align_y(Alignment::Center)
            .spacing(12),
        )
        .padding(15)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    } else {
        build_cards.into()
    };

    let builds = column![
        row![
            column![
                text("Твои сборки").size(16).color(TEXT),
                text("Реальные профили из библиотеки · избранное отображается первым")
                    .size(9).color(MUTED),
            ]
            .spacing(2),
            Space::new().width(Length::Fill),
            button(text("Все сборки").size(10).color(CYAN))
                .on_press(Message::Navigate(Page::Instances))
                .style(button::text),
        ]
        .align_y(Alignment::Center),
        builds_content,
    ]
    .spacing(10);

    let mut content = column![hero, platforms, builds]
        .spacing(16)
        .width(Length::Fill);

    if let Some(notice) = &app.notice {
        content = content.push(
            container(text(notice).size(10).color(TEXT))
                .padding([10, 14])
                .width(Length::Fill)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT)),
        );
    }
    content.into()
}

fn hero_banner(app: &App) -> Element<'_, Message> {
    let selected_instance = app.data.settings.selected_instance_id.as_ref()
        .and_then(|id| app.data.instances.iter().find(|instance| &instance.id.0 == id));
    let play_message = selected_instance
        .map(|instance| Message::LaunchInstance(instance.id.0.clone()))
        .unwrap_or(Message::Navigate(Page::Instances));
    let selected_label = selected_instance
        .map(|instance| format!("Профиль запуска · {} · {}", instance.name, instance.game_version))
        .unwrap_or_else(|| "Выбери профиль запуска в библиотеке сборок".to_owned());
    let account_label = app.data.settings.selected_account_id.as_ref()
        .and_then(|id| app.data.accounts.iter().find(|account| &account.id == id))
        .map(|account| format!("Аккаунт · {}", account.name))
        .unwrap_or_else(|| "Аккаунт не выбран".to_owned());

    let overlay = container(
        row![
            column![
                text("GlowstoneCL").size(34).color(TEXT),
                text("Твой лаунчер для Minecraft и Horizon").size(15).color(TEXT),
                text("Профили, моды и игровые аккаунты — в одном месте.")
                    .size(10).color(MUTED),
                Space::new().height(8),
                row![
                    icon("play", CYAN, 13.0),
                    text(selected_label).size(9).color(TEXT),
                ].spacing(7).align_y(Alignment::Center),
                text(account_label).size(8).color(MUTED),
                Space::new().height(7),
                row![
                    primary_button(
                        if app.launch_busy.is_some() { "Запуск..." } else { "Играть" },
                        play_message,
                    ),
                    tonal_button("Выбрать профиль", Message::Navigate(Page::Instances)),
                    quiet_button("Настройки сборки", Message::Navigate(Page::Instances)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .spacing(3),
            Space::new().width(Length::Fill),
        ]
        .align_y(Alignment::Center)
        .padding(24),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Color::from_rgba(0.14, 0.18, 0.23, 0.40).into()),
        border: Border::default().rounded(18).width(1).color(EDGE),
        text_color: Some(TEXT),
        ..Default::default()
    });

    container(
        stack![
            image::Image::new(app.art.clone())
                .width(Length::Fill)
                .height(Length::Fixed(258.0))
                .content_fit(ContentFit::Cover)
                .border_radius(18.0),
            overlay,
        ]
        .width(Length::Fill)
        .height(Length::Fixed(258.0))
        .clip(true),
    )
    .width(Length::Fill)
    .height(Length::Fixed(258.0))
    .style(|_| glass_style(PANEL, EDGE_BRIGHT))
    .into()
}

fn platform_card(art: image::Handle, platform: PlatformChoice, selected: bool) -> Element<'static, Message> {
    let (title, subtitle, description, tint, accent, tags, crop) = match platform {
        PlatformChoice::Java => (
            "Minecraft Java",
            "Классическая Java Edition",
            "От Vanilla до крупных модпаков",
            Color::from_rgba(0.035, 0.19, 0.09, 0.64),
            GREEN,
            ["Forge", "Fabric", "NeoForge", "Quilt"],
            Rectangle::<u32> { x: 0, y: 115, width: 700, height: 255 },
        ),
        PlatformChoice::Horizon => (
            "Minecraft Horizon",
            "Официальный Rust runtime",
            "Microsoft-аккаунт и официальные Nightly-сборки",
            Color::from_rgba(0.23, 0.10, 0.045, 0.66),
            ORANGE,
            ["HMOD", "HNMOD", "Official", "Online"],
            Rectangle::<u32> { x: 190, y: 80, width: 510, height: 270 },
        ),
        PlatformChoice::HorizonOffline => (
            "Horizon Offline",
            "Неофициальный offline fork",
            "Без Microsoft-входа, нужны локальные файлы Minecraft 26.3",
            Color::from_rgba(0.18, 0.12, 0.25, 0.72),
            PURPLE,
            ["Offline", "26.3", "HMOD", "HNMOD"],
            Rectangle::<u32> { x: 190, y: 80, width: 510, height: 270 },
        ),
    };

    let mut chips = row![];
    for tag in tags {
        chips = chips.push(tag_chip(tag));
    }
    chips = chips.spacing(6);

    let foreground = container(
        row![
            column![
                text(title).size(15).color(TEXT),
                text(subtitle).size(10).color(TEXT),
                text(description).size(9).color(MUTED),
                Space::new().height(5),
                chips,
            ]
            .spacing(4),
            Space::new().width(Length::Fill),
            button(icon("arrow-right", TEXT, 18.0))
                .on_press(Message::SelectPlatform(platform))
                .width(40)
                .height(40)
                .style(|theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(Color::from_rgba(0.12, 0.17, 0.24, 0.82).into());
                    style.text_color = TEXT;
                    style.border = Border::default().rounded(20).color(EDGE);
                    style
                }),
        ]
        .align_y(Alignment::Center)
        .spacing(12)
        .padding(17),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(tint.into()),
        border: Border::default()
            .rounded(16)
            .width(if selected { 1.5 } else { 1.0 })
            .color(if selected { accent } else { EDGE }),
        text_color: Some(TEXT),
        ..Default::default()
    });

    container(
        stack![
            image::Image::new(art)
                .crop(crop)
                .width(Length::Fill)
                .height(Length::Fixed(178.0))
                .content_fit(ContentFit::Cover)
                .border_radius(16.0),
            foreground,
        ]
        .width(Length::Fill)
        .height(Length::Fixed(178.0))
        .clip(true),
    )
    .width(Length::Fill)
    .height(Length::Fixed(178.0))
    .style(move |_| glass_style(
        if platform == PlatformChoice::Java {
            Color::from_rgba(0.04, 0.15, 0.07, 0.55)
        } else {
            Color::from_rgba(0.18, 0.09, 0.06, 0.55)
        },
        if selected { accent } else { EDGE },
    ))
    .into()
}

fn tag_chip(label: &'static str) -> Element<'static, Message> {
    container(text(label).size(8).color(TEXT))
        .padding([5, 8])
        .style(|_| glass_style(Color::from_rgba(0.06, 0.09, 0.14, 0.72), EDGE))
        .into()
}

fn pack_card(
    art: image::Handle,
    instance: GameInstance,
    index: usize,
    favorite: bool,
    mod_count: usize,
) -> Element<'static, Message> {
    let crops = [
        Rectangle::<u32> { x: 0, y: 20, width: 300, height: 220 },
        Rectangle::<u32> { x: 220, y: 0, width: 320, height: 240 },
        Rectangle::<u32> { x: 360, y: 60, width: 330, height: 220 },
        Rectangle::<u32> { x: 80, y: 160, width: 400, height: 210 },
    ];
    let id = instance.id.0.clone();
    let title = instance.name.clone();
    let subtitle = format!("Minecraft {} · {}", instance.game_version, loader_label(instance.loader));
    let crop = crops[index.min(3)];
    let favorite_icon = if favorite { CYAN } else { MUTED };

    container(
        column![
            image::Image::new(art)
                .crop(crop)
                .width(Length::Fill)
                .height(Length::Fixed(86.0))
                .content_fit(ContentFit::Cover)
                .border_radius(12.0),
            row![
                text(title).size(10).color(TEXT),
                Space::new().width(Length::Fill),
                button(icon("star", favorite_icon, 14.0))
                    .on_press(Message::ToggleFavorite(id.clone()))
                    .padding(5)
                    .style(button::text),
            ]
            .align_y(Alignment::Center),
            text(subtitle).size(8).color(MUTED),
            row![
                icon("puzzle", PURPLE, 11.0),
                text(format!("{mod_count} модов")).size(8).color(MUTED),
                Space::new().width(Length::Fill),
                button(row![icon("play", CYAN, 11.0), text("Играть").size(8).color(CYAN)].spacing(5))
                    .on_press(Message::LaunchInstance(id))
                    .padding([5, 8])
                    .style(button::text),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(5)
        .padding(9),
    )
    .width(Length::FillPortion(1))
    .style(|_| glass_style(PANEL, EDGE))
    .into()
}

fn right_rail(app: &App) -> Element<'_, Message> {
    let entries = news_entries();
    let mut news_content = column![
        row![
            text("Новости GlowstoneCL").size(13).color(TEXT),
            Space::new().width(Length::Fill),
            button(text("Все").size(9).color(CYAN))
                .on_press(Message::Navigate(Page::News))
                .style(button::text),
        ]
        .align_y(Alignment::Center),
        rule::horizontal(1).style(|_| rule::Style {
            color: DIVIDER,
            radius: iced::border::Radius::default(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }),
    ]
    .spacing(10);
    for (index, entry) in entries.iter().take(3).enumerate() {
        news_content = news_content.push(news_item(index, *entry));
    }
    let news = container(news_content)
        .padding(13)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE));

    let mut recent_content = column![
        row![
            text("Recent Play").size(13).color(TEXT),
            Space::new().width(Length::Fill),
            button(text("Все сборки").size(8).color(CYAN))
                .on_press(Message::Navigate(Page::Instances))
                .style(button::text),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(10);
    let mut recent_count = 0usize;
    for recent in app.recent_plays.iter().take(5) {
        if let Some(instance) = app.data.instances.iter()
            .find(|instance| instance.id.0 == recent.instance_id)
        {
            recent_content = recent_content.push(recent_play_item(instance.clone(), recent.clone()));
            recent_count += 1;
        }
    }
    if recent_count == 0 {
        let selected = app.data.settings.selected_instance_id.as_ref()
            .and_then(|id| app.data.instances.iter().find(|instance| &instance.id.0 == id));
        recent_content = recent_content.push(
            column![
                text("История пока пуста").size(10).color(TEXT),
                text("После первого запуска сборка появится здесь.").size(8).color(MUTED),
                if let Some(instance) = selected {
                    quiet_button("Запустить выбранную сборку", Message::LaunchInstance(instance.id.0.clone()))
                } else {
                    quiet_button("Выбрать сборку", Message::Navigate(Page::Instances))
                },
            ]
            .spacing(7),
        );
    }
    let recent = container(recent_content)
        .padding(13)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE));

    let status_label = if app.launch_busy.is_some() {
        "Подготовка игрового процесса"
    } else {
        "Готов к запуску"
    };
    let status = container(
        row![
            container(icon("check", GREEN, 16.0))
                .width(34)
                .height(34)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|_| glass_style(Color::from_rgba(0.04, 0.24, 0.12, 0.72), EDGE)),
            column![
                text(status_label).size(10).color(TEXT),
                text(format!("GlowstoneCL v{} · {} сборок · {} аккаунтов",
                    env!("CARGO_PKG_VERSION"), app.data.instances.len(), app.data.accounts.len()))
                    .size(8).color(MUTED),
            ]
            .spacing(3),
        ]
        .spacing(9)
        .align_y(Alignment::Center),
    )
    .padding(12)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE));

    column![news, recent, status]
        .spacing(12)
        .width(Length::Fill)
        .into()
}

#[derive(Debug, Clone, Copy)]
struct NewsEntry {
    icon: &'static str,
    title: &'static str,
    summary: &'static str,
    body: &'static str,
    date: &'static str,
    accent: Color,
}

fn news_entries() -> [NewsEntry; 4] {
    [
        NewsEntry {
            icon: "diamond",
            title: "GlowstoneCL — новый этап",
            summary: "Единая библиотека Minecraft Java и Horizon.",
            body: "GlowstoneCL объединяет профили Minecraft Java, официальный Horizon и отдельный Horizon Offline. У каждой сборки собственная рабочая папка, а выбор аккаунта и управление профилями доступны из одного приложения.",
            date: "21 ноября 2026",
            accent: CYAN,
        },
        NewsEntry {
            icon: "image",
            title: "Обновление интерфейса",
            summary: "Стеклянные панели, быстрый запуск и избранное.",
            body: "Главная страница получила более компактную навигацию, центральную панель запуска и правую колонку с новостями и Recent Play. Карточки используют реальные сборки из локальной библиотеки. Избранные профили сохраняются между запусками лаунчера.",
            date: "21 ноября 2026",
            accent: PURPLE,
        },
        NewsEntry {
            icon: "puzzle",
            title: "Каталог модов",
            summary: "Отдельные источники для Java и Horizon.",
            body: "Для Java доступен каталог Modrinth с фильтрами по версии Minecraft и загрузчику. Для Horizon используется отдельный Horizon Registry и формат HMOD. GlowstoneCL проверяет контрольные суммы и управляет только теми файлами, которые установил сам.",
            date: "21 ноября 2026",
            accent: GREEN,
        },
        NewsEntry {
            icon: "shield",
            title: "Безопасность и сохранность данных",
            summary: "Учётные данные и история запусков.",
            body: "Microsoft refresh token хранится через системное хранилище учётных данных. Недавние запуски записываются отдельно от основного файла настроек, чтобы обновление истории не затрагивало аккаунты и параметры пользователя.",
            date: "21 ноября 2026",
            accent: ORANGE,
        },
    ]
}

fn news_item(index: usize, entry: NewsEntry) -> Element<'static, Message> {
    button(
        row![
            container(icon(entry.icon, entry.accent, 17.0))
                .width(36)
                .height(36)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| glass_style(
                    Color::from_rgba(entry.accent.r, entry.accent.g, entry.accent.b, 0.14),
                    EDGE,
                )),
            column![
                text(entry.title).size(9).color(TEXT),
                text(entry.summary).size(8).color(MUTED),
                text(entry.date).size(7).color(SUBTLE),
            ]
            .spacing(3),
        ]
        .spacing(9)
        .align_y(Alignment::Center),
    )
    .on_press(Message::OpenNews(index))
    .width(Length::Fill)
    .padding(3)
    .style(|theme, status| {
        let mut style = button::text(theme, status);
        style.background = Some(Color::TRANSPARENT.into());
        style.text_color = TEXT;
        style
    })
    .into()
}

fn recent_play_item(instance: GameInstance, recent: store::RecentPlay) -> Element<'static, Message> {
    let id = instance.id.0.clone();
    row![
        container(icon("play", CYAN, 13.0))
            .width(30)
            .height(30)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(|_| glass_style(CYAN_DARK, EDGE)),
        column![
            text(instance.name).size(9).color(TEXT),
            text(format!("{} · {}", instance.game_version, loader_label(instance.loader)))
                .size(8).color(MUTED),
            text(relative_play_time(recent.launched_at)).size(7).color(SUBTLE),
        ]
        .spacing(3),
        Space::new().width(Length::Fill),
        button(icon("play", CYAN, 12.0))
            .on_press(Message::LaunchInstance(id))
            .padding(7)
            .style(button::text),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn relative_play_time(timestamp: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let elapsed = now.saturating_sub(timestamp);
    if elapsed < 60 {
        "Только что".to_owned()
    } else if elapsed < 3_600 {
        format!("{} мин. назад", elapsed / 60)
    } else if elapsed < 86_400 {
        format!("{} ч. назад", elapsed / 3_600)
    } else if elapsed < 604_800 {
        format!("{} дн. назад", elapsed / 86_400)
    } else {
        format!("{} дн. назад", elapsed / 86_400)
    }
}

fn news_page(app: &App) -> Element<'_, Message> {
    let entries = news_entries();
    if let Some(index) = app.selected_news.filter(|index| *index < entries.len()) {
        let entry = entries[index];
        return column![
            row![
                quiet_button("← Все новости", Message::Navigate(Page::News)),
                Space::new().width(Length::Fill),
                status_chip(entry.date, PANEL_LIGHT, MUTED),
            ]
            .align_y(Alignment::Center),
            container(
                column![
                    icon(entry.icon, entry.accent, 28.0),
                    text(entry.title).size(22).color(TEXT),
                    text(entry.summary).size(11).color(MUTED),
                    rule::horizontal(1).style(|_| rule::Style {
                        color: DIVIDER,
                        radius: iced::border::Radius::default(),
                        fill_mode: rule::FillMode::Full,
                        snap: true,
                    }),
                    text(entry.body).size(11).color(TEXT),
                ]
                .spacing(14),
            )
            .padding(22)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE_BRIGHT)),
        ]
        .spacing(14)
        .width(Length::Fill)
        .into();
    }

    let mut list = column![
        section_header("НОВОСТИ GLOWSTONECL", "Изменения и возможности, доступные в текущей версии.")
    ]
    .spacing(12)
    .width(Length::Fill);
    if app.data.settings.show_update_notes {
        list = list.push(update_notes_panel(app));
    } else {
        list = list.push(
            row![
                column![
                    text("ПРОВЕРКА ОБНОВЛЕНИЙ").size(9).color(CYAN),
                    text(if app.updates_busy { "Проверяю изменения на GitHub…" } else if let Some(error) = &app.updates_error { error.as_str() } else { "Журнал скрыт в настройках, но проверку можно запустить вручную." })
                        .size(8).color(MUTED),
                ].spacing(4).width(Length::Fill),
                primary_button(if app.updates_busy { "Проверка…" } else { "Проверить обновления" }, Message::CheckUpdates),
            ].align_y(Alignment::Center).spacing(9)
        );
    }
    for (index, entry) in entries.iter().enumerate() {
        let entry = *entry;
        list = list.push(
            button(
                row![
                    container(icon(entry.icon, entry.accent, 22.0))
                        .width(48)
                        .height(48)
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(move |_| glass_style(
                            Color::from_rgba(entry.accent.r, entry.accent.g, entry.accent.b, 0.14),
                            EDGE,
                        )),
                    column![
                        text(entry.title).size(13).color(TEXT),
                        text(entry.summary).size(9).color(MUTED),
                        text(entry.date).size(8).color(SUBTLE),
                    ]
                    .spacing(5),
                    Space::new().width(Length::Fill),
                    icon("chevron-right", CYAN, 15.0),
                ]
                .align_y(Alignment::Center)
                .spacing(12),
            )
            .on_press(Message::OpenNews(index))
            .width(Length::Fill)
            .padding(14)
            .style(|theme, status| {
                let mut style = button::secondary(theme, status);
                style.background = Some(PANEL.into());
                style.text_color = TEXT;
                style.border = Border::default().rounded(14).width(1).color(EDGE);
                style
            }),
        );
    }
    list.into()
}

fn quick_item(
    icon_name: &'static str,
    title: &'static str,
    subtitle: String,
    page: Page,
) -> Element<'static, Message> {
    button(
        row![
            container(icon(icon_name, CYAN, 16.0))
                .width(34)
                .height(34)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|_| glass_style(CYAN_DARK, EDGE)),
            column![
                text(title).size(9).color(MUTED),
                text(subtitle).size(10).color(TEXT),
            ]
            .spacing(3),
            Space::new().width(Length::Fill),
            icon("chevron-right", CYAN, 13.0),
        ]
        .align_y(Alignment::Center)
        .spacing(9),
    )
    .on_press(Message::Navigate(page))
    .width(Length::Fill)
    .padding(4)
    .style(|theme, status| {
        let mut style = button::text(theme, status);
        style.background = Some(Color::TRANSPARENT.into());
        style.text_color = TEXT;
        style
    })
    .into()
}

fn version_filters_view(app: &App) -> Element<'_, Message> {
    if app.platform != PlatformChoice::Java {
        return Space::new().height(0).into();
    }

    row![
        choice_button(
            "Релизы",
            app.show_release_versions,
            Message::SetVersionFilter(VersionFilter::Release, !app.show_release_versions),
        ),
        choice_button(
            "Snapshots",
            app.show_snapshot_versions,
            Message::SetVersionFilter(VersionFilter::Snapshot, !app.show_snapshot_versions),
        ),
        choice_button(
            "Beta",
            app.show_beta_versions,
            Message::SetVersionFilter(VersionFilter::Beta, !app.show_beta_versions),
        ),
        choice_button(
            "Alpha / Classic",
            app.show_alpha_versions,
            Message::SetVersionFilter(VersionFilter::Alpha, !app.show_alpha_versions),
        ),
    ]
    .spacing(6)
    .into()
}

fn version_choices_view(app: &App) -> Element<'_, Message> {
    let query = app.version_query.trim().to_ascii_lowercase();
    let matches: Vec<_> = app
        .version_choices
        .iter()
        .filter(|choice| {
            let kind_visible = if app.platform != PlatformChoice::Java {
                true
            } else {
                match choice.kind.as_str() {
                    "Релиз" | "Последний релиз" => app.show_release_versions,
                    "Snapshot" | "Последний snapshot" => app.show_snapshot_versions,
                    "Старая Beta" => app.show_beta_versions,
                    "Старая Alpha / Classic" => app.show_alpha_versions,
                    _ => true,
                }
            };
            kind_visible && (
                query.is_empty()
                    || choice.id.to_ascii_lowercase().contains(&query)
                    || choice.label.to_ascii_lowercase().contains(&query)
                    || choice.kind.to_ascii_lowercase().contains(&query)
            )
        })
        .collect();

    let has_matches = !matches.is_empty();
    let mut choices = column![].spacing(4);
    for choice in matches {
        let active = app.instance_version == choice.id;
        let id = choice.id.clone();
        let label = choice.label.clone();
        choices = choices.push(
            button(text(label).size(9).color(if active { TEXT } else { MUTED }))
                .on_press(Message::VersionSelected(id))
                .width(Length::Fill)
                .padding([6, 9])
                .style(move |theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(
                        if active { PANEL_LIGHT } else { Color::TRANSPARENT }.into()
                    );
                    style.text_color = if active { CYAN } else { MUTED };
                    style.border = Border::default().rounded(7).width(1).color(
                        if active { EDGE_BRIGHT } else { EDGE }
                    );
                    style
                }),
        );
    }

    let content: Element<'_, Message> = if app.versions_busy {
        container(text("Загружаю каталог версий…").size(9).color(MUTED))
            .padding(8)
            .width(Length::Fill)
            .into()
    } else if let Some(error) = &app.versions_error {
        container(
            column![
                text(error.clone()).size(9).color(RED),
                text("Можно ввести ID версии вручную или повторить загрузку списка.")
                    .size(8)
                    .color(MUTED),
            ]
            .spacing(4),
        )
        .padding(8)
        .width(Length::Fill)
        .into()
    } else if app.version_choices.is_empty() {
        container(text("Каталог пока не загружен. Нажми «Обновить» или введи ID вручную.")
            .size(9).color(MUTED))
            .padding(8)
            .width(Length::Fill)
            .into()
    } else if !has_matches {
        container(text("Ничего не найдено. Попробуй другой запрос или введи ID вручную.")
            .size(9).color(MUTED))
            .padding(8)
            .width(Length::Fill)
            .into()
    } else {
        scrollable(choices)
            .height(Length::Fixed(132.0))
            .width(Length::Fill)
            .into()
    };

    container(content)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL_LIGHT, EDGE))
        .into()
}

fn instance_creator_modal(app: &App) -> Element<'_, Message> {
    let loaders: &[LoaderKind] = match app.platform {
        PlatformChoice::Java if app.client == ClientDistribution::Glowstone => {
            &[LoaderKind::Fabric]
        }
        PlatformChoice::Java => &[
            LoaderKind::Vanilla,
            LoaderKind::Fabric,
            LoaderKind::Forge,
            LoaderKind::NeoForge,
            LoaderKind::Quilt,
        ],
        PlatformChoice::Horizon | PlatformChoice::HorizonOffline => &[
            LoaderKind::HorizonContent,
            LoaderKind::HorizonNative,
        ],
    };

    let mut loader_buttons = row![];
    for loader in loaders {
        loader_buttons = loader_buttons.push(loader_button(*loader, app.loader));
    }
    loader_buttons = loader_buttons.spacing(7);

    let client_selector: Element<'_, Message> = if app.platform == PlatformChoice::Java {
        column![
            text("Клиентская сборка").size(9).color(MUTED),
            row![
                choice_button(
                    "Minecraft Vanilla",
                    app.client == ClientDistribution::Vanilla,
                    Message::SelectClient(ClientDistribution::Vanilla),
                ),
                choice_button(
                    "Glowstone Java",
                    app.client == ClientDistribution::Glowstone,
                    Message::SelectClient(ClientDistribution::Glowstone),
                ),
            ]
            .spacing(7),
            text("Для первой тестовой сборки автоматически выбраны Minecraft 1.21.1 и Fabric. Клиент установится в папку mods при первом запуске.")
                .size(8)
                .color(SUBTLE),
        ]
        .spacing(6)
        .into()
    } else {
        Space::new().height(0).into()
    };

    let form = container(
        column![
            row![
                column![
                    text("Новая сборка").size(15).color(TEXT),
                    text("Создай отдельный профиль с собственными модами, настройками и мирами.")
                        .size(9).color(MUTED),
                ]
                .spacing(3),
                Space::new().width(Length::Fill),
                status_chip("НОВЫЙ ПРОФИЛЬ", CYAN_DARK, CYAN),
                quiet_button("Закрыть", Message::CloseCreateInstance),
            ]
            .align_y(Alignment::Center),
            text("Название").size(9).color(MUTED),
            text_input("Например, My Survival", &app.instance_name)
                .on_input(Message::InstanceNameChanged)
                .padding(10)
                .size(11),
            text_input("Описание сборки (необязательно)", &app.instance_description)
                .on_input(Message::InstanceDescriptionChanged)
                .padding(10)
                .size(10),
            text("Платформа Minecraft").size(9).color(MUTED),
            row![
                choice_button("Minecraft Java", app.platform == PlatformChoice::Java, Message::SelectPlatform(PlatformChoice::Java)),
                choice_button("Horizon", app.platform == PlatformChoice::Horizon, Message::SelectPlatform(PlatformChoice::Horizon)),
                choice_button("Horizon Offline", app.platform == PlatformChoice::HorizonOffline, Message::SelectPlatform(PlatformChoice::HorizonOffline)),
            ].spacing(7),
            text(match app.platform {
                PlatformChoice::Java => "Версия Minecraft Java",
                PlatformChoice::Horizon => "Версия Horizon Runtime",
                PlatformChoice::HorizonOffline => "Версия Horizon Offline Runtime",
            }).size(9).color(MUTED),
            text_input(
                match app.platform {
                    PlatformChoice::Java => "ID версии: 1.21.1, b1.7.3, a1.0.16…",
                    PlatformChoice::Horizon => "ID сборки: stable или nightly-YYYY-MM-DD-commit",
                    PlatformChoice::HorizonOffline => "ID сборки offline fork-а или stable",
                },
                &app.instance_version,
            )
                .on_input(Message::InstanceVersionChanged)
                .padding(10)
                .size(11),
            row![
                text_input(
                    match app.platform {
                        PlatformChoice::Java => "Фильтр: release, snapshot, beta, alpha…",
                        PlatformChoice::Horizon => "Фильтр релизов Horizon…",
                        PlatformChoice::HorizonOffline => "Фильтр релизов Horizon Offline…",
                    },
                    &app.version_query,
                )
                    .on_input(Message::VersionQueryChanged)
                    .padding(9)
                    .size(10)
                    .width(Length::Fill),
                quiet_button("Обновить", Message::ReloadVersionCatalog),
            ]
            .spacing(8),
            version_filters_view(app),
            version_choices_view(app),
            client_selector,
            text(if app.platform == PlatformChoice::Java {
                "Загрузчик сторонних модов"
            } else {
                "Платформа"
            }).size(9).color(MUTED),
            loader_buttons,
            if app.platform == PlatformChoice::Java {
                column![
                    text("Java runtime").size(9).color(MUTED),
                    row![
                        text_input("Пусто = автоматически подобрать Java", &app.create_java_path)
                            .on_input(Message::CreateJavaPathChanged).padding(9).size(9).width(Length::Fill),
                        quiet_button("Обзор", Message::PickCreateJava),
                    ].spacing(8),
                    text("Память JVM · можно оставить значения по умолчанию").size(9).color(MUTED),
                    row![
                        column![
                            text("Минимум").size(8).color(SUBTLE),
                            text_input(if app.loader == LoaderKind::Vanilla { "Авто — 1G" } else { "Авто — 2G" }, &app.create_memory_min).on_input(Message::CreateMemoryMinChanged).padding(9).size(10),
                        ].spacing(4).width(Length::Fill),
                        column![
                            text("Максимум").size(8).color(SUBTLE),
                            text_input(if app.loader == LoaderKind::Vanilla { "Авто — 4G" } else { "Авто — 6G" }, &app.create_memory_max).on_input(Message::CreateMemoryMaxChanged).padding(9).size(10),
                        ].spacing(4).width(Length::Fill),
                    ].spacing(8),
                ].spacing(7)
            } else {
                column![
                    text("Java и память настраиваются выбранным Horizon runtime автоматически.")
                        .size(8).color(MUTED),
                ]
            },
            row![
                Space::new().width(Length::Fill),
                quiet_button("Отмена", Message::CloseCreateInstance),
                quiet_button("Импортировать модпак", Message::PickLocalModpack),
                primary_button("Создать сборку", Message::CreateInstance),
            ].spacing(8),
        ]
        .spacing(8),
    )
    .padding(16)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE_BRIGHT));

    let dimmer: Element<'_, Message> = container(
        Space::new().width(Length::Fill).height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Color::from_rgba(0.015, 0.02, 0.03, 0.80).into()),
        ..Default::default()
    })
    .into();

    let modal: Element<'_, Message> = container(scrollable(form).height(Length::Fill))
        .width(Length::Fill)
        .max_width(760)
        .height(Length::Fill)
        .max_height(760)
        .padding(18)
        .style(|_| glass_style(Color::from_rgba(0.10, 0.12, 0.15, 0.99), EDGE_BRIGHT))
        .into();
    let centered: Element<'_, Message> = container(modal)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into();

    stack![dimmer, centered]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn instances_page(app: &App) -> Element<'_, Message> {
    let toolbar = row![
        column![
            text("Мои сборки").size(20).color(TEXT),
            text(format!("{} игровых профилей · Java и Horizon хранятся отдельно", app.data.instances.len()))
                .size(9).color(MUTED),
        ]
        .spacing(3),
        Space::new().width(Length::Fill),
        primary_button("＋ Создать сборку", Message::OpenCreateInstance),
    ]
    .align_y(Alignment::Center);

    let creator: Element<'_, Message> = Space::new().height(0).into();

    let mut list = column![].spacing(9).width(Length::Fill);
    if app.data.instances.is_empty() {
        list = list.push(
            container(
                column![
                    icon("instances", SUBTLE, 30.0),
                    text("Библиотека пока пустая").size(14).color(TEXT),
                    text("Создай первую сборку кнопкой сверху или щёлкни правой кнопкой по свободной области.")
                        .size(9)
                        .color(MUTED),
                    primary_button("＋ Создать первую сборку", Message::OpenCreateInstance),
                ]
                .spacing(9)
                .align_x(Alignment::Center),
            )
            .padding(25)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE)),
        );
    } else {
        let mut sorted: Vec<_> = app.data.instances.iter().collect();
        sorted.sort_by_key(|instance| {
            app.data.settings.selected_instance_id.as_deref() != Some(instance.id.0.as_str())
        });
        for instance in sorted {
            let selected = app.data.settings.selected_instance_id.as_deref() == Some(instance.id.0.as_str());
            list = list.push(instance_card(instance, selected));
        }
    }

    // A dedicated empty strip below the profile list acts as a context-menu target.
    // Right-clicking it opens the same real profile creator as the toolbar button.
    let context_strip = mouse_area(
        container(
            row![
                icon("plus", SUBTLE, 16.0),
                text("Пустая область · правая кнопка мыши — создать сборку")
                    .size(9)
                    .color(SUBTLE),
                Space::new().width(Length::Fill),
            ]
            .align_y(Alignment::Center)
            .padding([14, 16]),
        )
        .width(Length::Fill)
        .height(Length::Fixed(168.0))
        .align_y(Alignment::Center)
        .style(|_| glass_style(Color::from_rgba(1.0, 1.0, 1.0, 0.16), EDGE)),
    )
    .on_right_press(Message::OpenCreateInstance)
    .interaction(iced::mouse::Interaction::ContextMenu);

    let base: Element<'_, Message> = column![
        toolbar,
        creator,
        list,
        context_strip,
    ]
    .spacing(12)
    .width(Length::Fill)
    .into();

    base
}

fn loader_button(loader: LoaderKind, current: LoaderKind) -> Element<'static, Message> {
    let active = loader == current;
    button(
        row![
            icon(loader_icon(loader), if active { CYAN } else { MUTED }, 16.0),
            text(loader_label(loader)).size(9).color(if active { TEXT } else { MUTED }),
        ].spacing(7).align_y(Alignment::Center)
    )
        .on_press(Message::SelectLoader(loader))
        .padding([8, 10])
        .style(move |theme, status| {
            let mut style = button::secondary(theme, status);
            style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
            style.text_color = if active { CYAN } else { MUTED };
            style.border = Border::default().rounded(10).width(1).color(if active { EDGE_BRIGHT } else { EDGE });
            style
        })
        .into()
}

fn choice_button(label: &'static str, active: bool, message: Message) -> Element<'static, Message> {
    button(
        row![
            icon(if active { "check-circle" } else { "circle" }, if active { CYAN } else { SUBTLE }, 13.0),
            text(label).size(10).color(if active { TEXT } else { MUTED }),
        ].spacing(6).align_y(Alignment::Center)
    )
        .on_press(message)
        .padding([9, 12])
        .style(move |theme, status| {
            let mut style = button::secondary(theme, status);
            style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
            style.text_color = if active { CYAN } else { MUTED };
            style.border = Border::default().rounded(11).width(1).color(if active { EDGE_BRIGHT } else { EDGE });
            style
        })
        .into()
}

fn java_provider_choice(
    label: &'static str,
    description: &'static str,
    monogram: &'static str,
    accent: Color,
    active: bool,
    message: Message,
) -> Element<'static, Message> {
    button(
        row![
            container(text(monogram).size(12).color(if active { accent } else { SUBTLE }))
                .width(40)
                .height(40)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| glass_style(
                    if active { CYAN_DARK } else { PANEL },
                    if active { EDGE_BRIGHT } else { EDGE },
                )),
            column![
                text(label).size(10).color(if active { TEXT } else { MUTED }),
                text(description).size(8).color(SUBTLE),
            ]
            .spacing(3)
            .width(Length::Fill),
            icon(
                if active { "check-circle" } else { "circle" },
                if active { CYAN } else { SUBTLE },
                15.0,
            ),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .on_press(message)
    .padding(9)
    .width(Length::Fill)
    .style(move |theme, status| {
        let mut style = button::secondary(theme, status);
        style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
        style.text_color = if active { TEXT } else { MUTED };
        style.border = Border::default()
            .rounded(11)
            .width(1)
            .color(if active { EDGE_BRIGHT } else { EDGE });
        if matches!(status, button::Status::Hovered) {
            style.background = Some(if active { CYAN_DARK } else { PANEL }.into());
        }
        style
    })
    .into()
}

fn instance_card(instance: &GameInstance, selected: bool) -> Element<'static, Message> {
    let platform = match instance.platform {
        GamePlatform::Java => "Minecraft Java",
        GamePlatform::Horizon => "Minecraft Horizon",
        GamePlatform::HorizonOffline => "Horizon Offline (неофициальная сборка)",
    };
    let state = match instance.state {
        InstanceState::NotInstalled => "Не установлена",
        InstanceState::Ready => "Готова",
        InstanceState::Broken => "Требует проверки",
        InstanceState::Updating => "Обновляется",
    };
    let client_label = match instance.client {
        ClientDistribution::Vanilla => "Vanilla",
        ClientDistribution::Glowstone => "Glowstone Java",
    };
    let details = if instance.platform == GamePlatform::Java {
        format!(
            "{} · {} · {} · {}",
            platform,
            instance.game_version,
            client_label,
            loader_label(instance.loader),
        )
    } else {
        format!("{} · {} · {}", platform, instance.game_version, loader_label(instance.loader))
    };
    let account_id = instance.id.0.clone();
    let description: Element<'static, Message> = if instance.description.trim().is_empty() {
        Space::new().height(Length::Fixed(0.0)).into()
    } else {
        text(instance.description.clone()).size(8).color(SUBTLE).into()
    };
    let mods_action: Element<'static, Message> = if supports_mod_catalog(instance) {
        quiet_button("Моды", Message::OpenInstanceMods(account_id.clone()))
    } else if instance.client == ClientDistribution::Glowstone {
        status_chip("GLOWSTONE", CYAN_DARK, CYAN)
    } else {
        status_chip("VANILLA", PANEL_LIGHT, MUTED)
    };

    container(
        row![
            instance_avatar(instance, 48.0),
            column![
                text(instance.name.clone()).size(12).color(TEXT),
                description,
                text(details)
                    .size(9)
                    .color(MUTED),
                text(state).size(8).color(SUBTLE),
            ]
            .spacing(4),
            Space::new().width(Length::Fill),
            if selected {
                status_chip("АКТИВНА", CYAN_DARK, CYAN)
            } else {
                quiet_button("Выбрать", Message::SelectInstance(account_id.clone()))
            },
            mods_action,
            quiet_button("Настройки", Message::OpenInstanceSettings(account_id.clone())),
            button(icon("play", CYAN, 15.0))
                .on_press(Message::LaunchInstance(account_id.clone()))
                .width(36)
                .height(36)
                .style(|theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(CYAN_DARK.into());
                    style.text_color = CYAN;
                    style.border = Border::default().rounded(18).color(EDGE_BRIGHT);
                    style
                }),
            button(icon("trash", RED, 14.0))
                .on_press(Message::DeleteInstance(account_id))
                .width(34)
                .height(34)
                .style(button::text),
        ]
        .spacing(11)
        .align_y(Alignment::Center),
    )
    .padding(13)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE))
    .into()
}

fn instance_settings_page(app: &App) -> Element<'_, Message> {
    let Some(instance_id) = app.instance_settings_id.as_deref() else {
        return column![
            section_header("НАСТРОЙКИ СБОРКИ", "Сначала выбери сборку в библиотеке."),
            primary_button("К сборкам", Message::Navigate(Page::Instances)),
        ].spacing(12).into();
    };
    let Some(instance) = app.data.instances.iter().find(|item| item.id.0 == instance_id) else {
        return column![
            section_header("СБОРКА НЕ НАЙДЕНА", "Выбранный профиль больше не существует."),
            primary_button("К сборкам", Message::Navigate(Page::Instances)),
        ].spacing(12).into();
    };

    let id = instance.id.0.clone();
    let is_java = instance.platform == GamePlatform::Java;
    let loader_choices: &[LoaderKind] = if is_java {
        &[LoaderKind::Vanilla, LoaderKind::Fabric, LoaderKind::Forge, LoaderKind::NeoForge, LoaderKind::Quilt]
    } else {
        &[LoaderKind::HorizonContent, LoaderKind::HorizonNative]
    };

    let mut loader_row = row![].spacing(7);
    for loader in loader_choices {
        loader_row = loader_row.push(loader_button(*loader, app.instance_settings_loader));
    }

    let launch_controls = column![
        text("ПАМЯТЬ JVM").size(9).color(CYAN),
        row![
            column![
                text("Минимум").size(8).color(MUTED),
                text_input("1G", &app.instance_settings.memory_min)
                    .on_input(Message::InstanceMemoryMinChanged).padding(9).size(10),
            ].spacing(5).width(Length::Fill),
            column![
                text("Максимум").size(8).color(MUTED),
                text_input("4G", &app.instance_settings.memory_max)
                    .on_input(Message::InstanceMemoryMaxChanged).padding(9).size(10),
            ].spacing(5).width(Length::Fill),
        ].spacing(10),
        text("JAVA EXECUTABLE").size(9).color(CYAN),
        row![
            text_input("Пусто = Java runtime, выбранный автоматически", &app.instance_settings.java_path)
                .on_input(Message::InstanceJavaPathChanged).padding(9).size(10).width(Length::Fill),
            quiet_button("Обзор", Message::PickInstanceJava),
        ].spacing(8),
        text("ПУТЬ К ФАЙЛУ JAVA. Например: /usr/lib/jvm/java-25-openjdk/bin/java")
            .size(8).color(SUBTLE),
        choice_button(
            "Сворачивать лаунчер в трей при запуске этой сборки",
            app.instance_settings.minimize_to_tray_on_launch,
            Message::ToggleInstanceMinimizeToTray(!app.instance_settings.minimize_to_tray_on_launch),
        ),
        text("JVM ARGUMENTS").size(9).color(CYAN),
        text_input("-XX:+UseZGC; -XX:+AlwaysPreTouch", &app.instance_settings.jvm_args)
            .on_input(Message::InstanceJvmArgsChanged).padding(9).size(9),
        text("GAME ARGUMENTS").size(9).color(CYAN),
        text_input("--demo; --fullscreen", &app.instance_settings.game_args)
            .on_input(Message::InstanceGameArgsChanged).padding(9).size(9),
        text("РАЗРЕШЕНИЕ").size(9).color(CYAN),
        row![
            column![
                text("Ширина").size(8).color(MUTED),
                text_input("1280", &app.instance_settings.resolution_width)
                    .on_input(Message::InstanceResolutionWidthChanged).padding(9).size(10),
            ].spacing(5).width(Length::Fill),
            column![
                text("Высота").size(8).color(MUTED),
                text_input("720", &app.instance_settings.resolution_height)
                    .on_input(Message::InstanceResolutionHeightChanged).padding(9).size(10),
            ].spacing(5).width(Length::Fill),
        ].spacing(10),
        text("Переменные окружения · KEY=VALUE, разделяй записи точкой с запятой. Не сохраняй здесь пароли и токены.")
            .size(8).color(MUTED),
        text_input("MANGOHUD=1; __GL_THREADED_OPTIMIZATIONS=0", &app.instance_settings.environment_variables)
            .on_input(Message::InstanceEnvironmentChanged).padding(9).size(9),
    ].spacing(8);

    let mut content = column![
        row![
            column![
                section_header("НАСТРОЙКИ СБОРКИ", &format!("{} · Minecraft {}", instance.name, instance.game_version)),
                text(format!("{} · {}", instance.platform.label(), loader_label(instance.loader)))
                    .size(9).color(MUTED),
            ].spacing(4).width(Length::Fill),
            quiet_button("← Сборки", Message::Navigate(Page::Instances)),
            primary_button("Сохранить", Message::SaveInstanceSettings),
        ].align_y(Alignment::Center).spacing(8),
        preference_panel(
            "ЗАГРУЗЧИК",
            "Смена загрузчика сохранится в профиле. При следующем запуске GlowstoneCL подготовит выбранный loader; существующие моды могут быть несовместимы с новым загрузчиком.",
            loader_row.into(),
        ),
    ].spacing(12).width(Length::Fill);

    if is_java {
        content = content.push(preference_panel(
            "ПАРАМЕТРЫ ЗАПУСКА",
            "Память указывается в M или G. Дополнительные аргументы вводи через точку с запятой: каждый станет отдельным аргументом процесса.",
            launch_controls.into(),
        ));
    } else {
        content = content.push(preference_panel(
            "ПАРАМЕТРЫ HORIZON",
            "Эти настройки Java не применяются к Horizon runtime. Доступны загрузчик и управление локальными данными сборки.",
            text("Java runtime, JVM arguments и память управляются самим Horizon.").size(9).color(MUTED).into(),
        ));
    }

    let mut worlds = column![].spacing(7);
    if app.instance_worlds.is_empty() {
        worlds = worlds.push(text("Сохранённых миров не найдено.").size(9).color(MUTED));
    } else {
        for world in &app.instance_worlds {
            worlds = worlds.push(
                row![
                    icon("globe", GREEN, 15.0),
                    column![
                        text(world.name.clone()).size(10).color(TEXT),
                        text(format!("Изменён: {} · {}", world.modified_unix, format_file_size(world.size))).size(8).color(MUTED),
                    ].spacing(3).width(Length::Fill),
                    quiet_button("Удалить", Message::DeleteInstanceWorld(id.clone(), world.name.clone())),
                ].align_y(Alignment::Center).spacing(8)
            );
        }
    }
    content = content.push(preference_panel(
        "МИРЫ",
        "Миры находятся в отдельной папке saves этой сборки. Создание нового мира происходит в меню Minecraft, а не в файловом менеджере.",
        column![
            row![
                primary_button("Создать мир", Message::CreateWorld(id.clone())),
                quiet_button("Открыть папку worlds", Message::OpenInstanceFolder(id.clone(), "saves".to_owned())),
                quiet_button("Обновить", Message::RefreshInstanceContent),
            ].spacing(8),
            worlds,
        ].spacing(8).into(),
    ));

    if is_java {
        let mut servers = column![].spacing(7);
        if app.instance_servers.is_empty() {
            servers = servers.push(text("Список серверов пуст.").size(9).color(MUTED));
        } else {
            for (index, server) in app.instance_servers.iter().enumerate() {
                servers = servers.push(
                    row![
                        icon("server", CYAN, 15.0),
                        column![
                            text(server.name.clone()).size(10).color(TEXT),
                            text(server.ip.clone()).size(8).color(MUTED),
                        ].spacing(3).width(Length::Fill),
                        quiet_button("Удалить", Message::RemoveServer(id.clone(), index)),
                    ].align_y(Alignment::Center).spacing(8)
                );
            }
        }
        content = content.push(preference_panel(
            "СПИСОК СЕРВЕРОВ",
            "Изменения сохраняются в стандартный servers.dat и будут видны в меню «Сетевая игра» Minecraft.",
            column![
                text_input("Название сервера", &app.server_name_input)
                    .on_input(Message::ServerNameChanged).padding(9).size(9),
                row![
                    text_input("play.example.net:25565", &app.server_address_input)
                        .on_input(Message::ServerAddressChanged).padding(9).size(9).width(Length::Fill),
                    primary_button("Добавить", Message::AddServer),
                ].spacing(7),
                servers,
            ].spacing(8).into(),
        ));
    }

    if is_java {
        let mut mods_list = column![].spacing(7);
        if app.local_mod_files.is_empty() {
            mods_list = mods_list.push(text("JAR-файлы в папке mods не найдены.").size(9).color(MUTED));
        } else {
            for item in &app.local_mod_files {
                let enabled = item.enabled;
                let file_name = item.file_name.clone();
                let target_id = id.clone();
                let main_color = if enabled { TEXT } else { SUBTLE };
                let secondary_color = if enabled { MUTED } else { SUBTLE };
                mods_list = mods_list.push(
                    container(
                        row![
                            mod_icon_handle_state(
                                app.mod_icon_handles.get(&item.file_name).cloned(),
                                item.title.clone(),
                                enabled,
                            ),
                            column![
                                text(item.title.clone()).size(10).color(main_color),
                                text(format!("{} · {} · {}", item.version, item.file_name, format_file_size(item.size)))
                                    .size(8).color(secondary_color),
                                text(format!(
                                    "{} · {}",
                                    if enabled { "ВКЛЮЧЁН" } else { "ОТКЛЮЧЁН" },
                                    if item.managed { "GLOWSTONECL" } else { "ВРУЧНУЮ / МОДПАКОМ" }
                                ))
                                    .size(7).color(if enabled { GREEN } else { SUBTLE }),
                            ].spacing(3).width(Length::Fill),
                            toggler(enabled)
                                .size(19.0)
                                .on_toggle(move |next| {
                                    Message::SetInstalledModEnabled(target_id.clone(), file_name.clone(), next)
                                }),
                            quiet_button("Удалить", Message::RemoveInstalledModFile(id.clone(), item.file_name.clone())),
                        ].align_y(Alignment::Center).spacing(8)
                    )
                    .padding(9)
                    .width(Length::Fill)
                    .style(move |_| glass_style(
                        if enabled { PANEL_LIGHT } else { Color::from_rgba(0.09, 0.10, 0.12, 0.62) },
                        if enabled { EDGE } else { DIVIDER },
                    ))
                );
            }
        }
        content = content.push(preference_panel(
            "УСТАНОВЛЕННЫЕ МОДЫ",
            "Можно отключать и включать любые JAR-моды, в том числе добавленные вручную или через модпак. Отключение сохраняет файл и не загружает его в Minecraft.",
            column![
                row![
                    text(format!("{} файлов", app.local_mod_files.len())).size(9).color(MUTED),
                    Space::new().width(Length::Fill),
                    quiet_button("Открыть папку mods", Message::OpenInstanceFolder(id.clone(), "mods".to_owned())),
                    quiet_button("Обновить", Message::RefreshInstanceContent),
                ].align_y(Alignment::Center).spacing(7),
                mods_list,
            ].spacing(8).into(),
        ));
    } else {
        let mut horizon_mod_list = column![].spacing(7);
        if app.horizon_installed_mods.is_empty() {
            horizon_mod_list = horizon_mod_list.push(
                text("В этой сборке пока нет установленных Horizon Content-модов.")
                    .size(9).color(SUBTLE)
            );
        } else {
            for item in &app.horizon_installed_mods {
                let enabled = item.enabled;
                let project_id = item.id.clone();
                let target_id = id.clone();
                let main_color = if enabled { TEXT } else { SUBTLE };
                let secondary_color = if enabled { MUTED } else { SUBTLE };
                horizon_mod_list = horizon_mod_list.push(
                    container(
                        row![
                            mod_icon_state(item.icon_data.clone(), item.name.clone(), enabled),
                            column![
                                text(item.name.clone()).size(10).color(main_color),
                                text(format!("{} · {}", item.version, item.file_name)).size(8).color(secondary_color),
                                text(if enabled { "ВКЛЮЧЁН · HORIZON CONTENT" } else { "ОТКЛЮЧЁН · HORIZON CONTENT" })
                                    .size(7).color(if enabled { GREEN } else { SUBTLE }),
                            ].spacing(3).width(Length::Fill),
                            toggler(enabled)
                                .size(19.0)
                                .on_toggle(move |next| {
                                    Message::SetHorizonModEnabled(target_id.clone(), project_id.clone(), next)
                                }),
                            quiet_button(
                                "Удалить",
                                Message::RemoveHorizonMod(id.clone(), item.id.clone())
                            ),
                        ].align_y(Alignment::Center).spacing(8)
                    )
                    .padding(9)
                    .width(Length::Fill)
                    .style(move |_| glass_style(
                        if enabled { PANEL_LIGHT } else { Color::from_rgba(0.09, 0.10, 0.12, 0.62) },
                        if enabled { EDGE } else { DIVIDER },
                    ))
                );
            }
        }
        content = content.push(preference_panel(
            "HORIZON MODS",
            "Включай и отключай установленные HMOD без удаления файлов. Изменения применяются после перезапуска игры.",
            column![
                row![
                    text(format!("{} модов", app.horizon_installed_mods.len())).size(9).color(MUTED),
                    Space::new().width(Length::Fill),
                    quiet_button("Открыть каталог модов", Message::OpenInstanceMods(id.clone())),
                    quiet_button("Обновить", Message::RefreshInstanceContent),
                ].align_y(Alignment::Center).spacing(7),
                horizon_mod_list,
            ].spacing(8).into(),
        ));
    }

    let mut screenshots = column![].spacing(8);
    if app.instance_screenshots.is_empty() {
        screenshots = screenshots.push(text("Скриншоты пока не найдены.").size(9).color(MUTED));
    } else {
        let screenshot_dir = store::instance_directory(&id)
            .ok()
            .map(|directory| directory.join("screenshots"));
        for item in &app.instance_screenshots {
            let thumbnail: Element<'_, Message> = if let Some(directory) = &screenshot_dir {
                image::Image::new(image::Handle::from_path(directory.join(&item.name)))
                    .width(Length::Fixed(108.0))
                    .height(Length::Fixed(64.0))
                    .content_fit(ContentFit::Cover)
                    .into()
            } else {
                icon("image", SUBTLE, 20.0)
            };
            screenshots = screenshots.push(
                row![
                    thumbnail,
                    column![
                        text(item.name.clone()).size(9).color(TEXT),
                        text(format_file_size(item.size)).size(8).color(MUTED),
                    ].spacing(3).width(Length::Fill),
                    quiet_button("Удалить", Message::DeleteInstanceScreenshot(id.clone(), item.name.clone())),
                ].spacing(8).align_y(Alignment::Center)
            );
        }
    }
    content = content.push(preference_panel(
        "СКРИНШОТЫ",
        "Изображения хранятся в screenshots внутри этой сборки. Их можно открыть в файловом менеджере.",
        column![
            row![
                quiet_button("Открыть папку screenshots", Message::OpenInstanceFolder(id.clone(), "screenshots".to_owned())),
                quiet_button("Обновить", Message::RefreshInstanceContent),
            ].spacing(8),
            screenshots,
        ].spacing(8).into(),
    ));

    if let Some(notice) = &app.notice {
        content = content.push(
            container(text(notice.clone()).size(9).color(TEXT))
                .padding(10).width(Length::Fill)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
        );
    }
    content.into()
}

fn format_file_size(size: u64) -> String {
    if size >= 1_073_741_824 {
        format!("{:.1} GiB", size as f64 / 1_073_741_824.0)
    } else if size >= 1_048_576 {
        format!("{:.1} MiB", size as f64 / 1_048_576.0)
    } else if size >= 1024 {
        format!("{:.1} KiB", size as f64 / 1024.0)
    } else {
        format!("{size} B")
    }
}

fn wardrobe_account(app: &App) -> Option<&AccountProfile> {
    app.wardrobe_account_id.as_ref()
        .and_then(|id| app.data.accounts.iter().find(|account| &account.id == id))
}

fn ensure_wardrobe_account(app: &mut App) {
    let current_exists = app.wardrobe_account_id.as_ref().is_some_and(|id| {
        app.data.accounts.iter().any(|account| &account.id == id)
    });
    if !current_exists {
        app.wardrobe_account_id = app.data.settings.selected_account_id.clone()
            .filter(|id| app.data.accounts.iter().any(|account| &account.id == id))
            .or_else(|| app.data.accounts.first().map(|account| account.id.clone()));
    }
}

fn refresh_skin_preview(app: &mut App) {
    app.wardrobe_preview = app.wardrobe_selected_skin_id.as_ref()
        .and_then(|id| app.wardrobe_skin_previews.get(id).cloned());
}

fn refresh_skin_preview_cache(app: &mut App) {
    let account_uuid = wardrobe_account(app).map(|account| account.uuid.clone());
    let skin_ids: Vec<String> = app.wardrobe_skins.iter().map(|skin| skin.id.clone()).collect();
    app.wardrobe_skin_previews.clear();
    if let Some(account_uuid) = account_uuid {
        for skin_id in skin_ids {
            if let Ok(texture) = store::load_skin_pixels(&account_uuid, &skin_id) {
                app.wardrobe_skin_previews.insert(skin_id, texture);
            }
        }
    }
    refresh_skin_preview(app);
}

fn refresh_capes(app: &mut App) {
    let Some(account) = wardrobe_account(app) else {
        app.capes_entries.clear();
        app.capes_active_id = None;
        app.capes_selected_id = None;
        app.cape_preview_frames.clear();
        app.cape_preview_frame_index = 0;
        app.cape_preview_angle = 0.0;
        return;
    };
    match capes::load_collection(&account.uuid) {
        Ok(collection) => {
            app.capes_active_id = collection.active_cape_id.clone();
            app.capes_entries = collection.capes;
            if !app.capes_selected_id.as_ref().is_some_and(|id| {
                app.capes_entries.iter().any(|cape| &cape.id == id)
            }) {
                app.capes_selected_id = app.capes_active_id.clone()
                    .or_else(|| app.capes_entries.first().map(|cape| cape.id.clone()));
            }
        }
        Err(error) => {
            app.capes_entries.clear();
            app.capes_active_id = None;
            app.capes_selected_id = None;
            app.cape_preview_frames.clear();
            app.cape_preview_frame_index = 0;
            app.notice = Some(error);
        }
    }
    refresh_cape_preview(app);
}

fn refresh_cape_preview(app: &mut App) {
    let account_uuid = wardrobe_account(app).map(|account| account.uuid.clone());
    let selected_id = app.capes_selected_id.clone();
    app.cape_preview_frame_index = 0;
    app.cape_preview_angle = std::f32::consts::PI - 0.58;
    app.cape_preview_frames = match (account_uuid, selected_id) {
        (Some(account_uuid), Some(cape_id)) => match capes::load_frames(&account_uuid, &cape_id) {
            Ok(frames) => frames,
            Err(error) => {
                app.notice = Some(format!("Не удалось загрузить предпросмотр плаща: {error}"));
                Vec::new()
            }
        },
        _ => Vec::new(),
    };
}

fn refresh_wardrobe(app: &mut App) {
    let Some(account) = wardrobe_account(app) else {
        app.wardrobe_skins.clear();
        app.wardrobe_active_skin_id = None;
        app.wardrobe_selected_skin_id = None;
        app.rename_skin_name.clear();
        app.wardrobe_preview = None;
        app.wardrobe_skin_previews.clear();
        return;
    };
    match store::load_skin_collection(&account.uuid) {
        Ok(collection) => {
            app.wardrobe_active_skin_id = collection.active_skin_id.clone();
            app.wardrobe_skins = collection.skins;
            if !app.wardrobe_selected_skin_id.as_ref().is_some_and(|id| {
                app.wardrobe_skins.iter().any(|skin| &skin.id == id)
            }) {
                app.wardrobe_selected_skin_id = app.wardrobe_active_skin_id.clone()
                    .or_else(|| app.wardrobe_skins.first().map(|skin| skin.id.clone()));
            }
            app.rename_skin_name = app.wardrobe_selected_skin_id.as_ref()
                .and_then(|id| app.wardrobe_skins.iter().find(|skin| &skin.id == id))
                .map(|skin| skin.name.clone())
                .unwrap_or_default();
            refresh_skin_preview_cache(app);
        }
        Err(error) => {
            app.wardrobe_preview = None;
            app.wardrobe_skin_previews.clear();
            app.notice = Some(error);
        }
    }
}

fn capes_page(app: &App) -> Element<'_, Message> {
    let accounts: Vec<_> = app.data.accounts.iter().collect();
    if accounts.is_empty() {
        return column![
            section_header("GLOWSTONE CAPES", "Собственные плащи для Minecraft Java и Horizon."),
            container(
                column![
                    icon("user", PURPLE, 28.0),
                    text("Нет игровых аккаунтов").size(14).color(TEXT),
                    text("Сначала добавь offline-профиль или войди через Microsoft в разделе «Аккаунты».")
                        .size(10).color(MUTED),
                    primary_button("Перейти к аккаунтам", Message::Navigate(Page::Accounts)),
                ]
                .spacing(10)
                .align_x(Alignment::Center),
            )
            .padding(22)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE)),
        ]
        .spacing(14)
        .into();
    }

    let mut account_picker = row![].spacing(8).width(Length::Fill);
    for account in &accounts {
        let active = app.wardrobe_account_id.as_deref() == Some(account.id.as_str());
        let label = format!("{} · {}", account.name, account.kind.label());
        account_picker = account_picker.push(
            button(text(label).size(10).color(if active { CYAN } else { TEXT }))
                .on_press(Message::SelectWardrobeAccount(account.id.clone()))
                .padding([9, 13])
                .style(move |theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
                    style.text_color = if active { CYAN } else { TEXT };
                    style.border = Border::default().rounded(10).width(1)
                        .color(if active { EDGE_BRIGHT } else { EDGE });
                    style
                }),
        );
    }

    let Some(account) = wardrobe_account(app) else {
        return column![
            section_header("GLOWSTONE CAPES", "Собственные плащи для Minecraft Java и Horizon."),
            account_picker,
            text("Выбери игровой аккаунт.").size(10).color(MUTED),
        ]
        .spacing(12)
        .into();
    };

    let selected_skin = app.wardrobe_selected_skin_id.as_deref()
        .and_then(|id| app.wardrobe_skins.iter().find(|skin| skin.id == id))
        .or_else(|| app.wardrobe_active_skin_id.as_deref()
            .and_then(|id| app.wardrobe_skins.iter().find(|skin| skin.id == id)));
    let selected_skin_texture = selected_skin
        .and_then(|skin| app.wardrobe_skin_previews.get(&skin.id).cloned());
    let current_cape_frame = app.cape_preview_frames
        .get(app.cape_preview_frame_index)
        .cloned();

    let java_cape_instances: Vec<_> = app.data.instances.iter()
        .filter(|instance| {
            instance.platform == GamePlatform::Java
                && !matches!(instance.loader, LoaderKind::Vanilla)
        })
        .collect();
    let cape_game_mod_panel: Element<'_, Message> = if java_cape_instances.is_empty() {
        container(
            column![
                text("ОТРИСОВКА В MINECRAFT JAVA").size(9).color(CYAN),
                text("Чтобы плащ появился в игре, нужен клиентский мод. Создай Java-сборку с Fabric, Forge, NeoForge или Quilt — GlowstoneCL сможет установить Custom Capes в выбранную сборку.")
                    .size(9).color(MUTED),
                primary_button("Перейти к сборкам", Message::Navigate(Page::Instances)),
                text("Для Horizon нативный рендерер плащей пока не подключён.")
                    .size(8).color(SUBTLE),
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    } else {
        let mut instance_choices = column![
            text("ВЫБЕРИ JAVA-СБОРКУ").size(9).color(CYAN),
            text("Мод устанавливается отдельно в выбранный профиль и не меняет остальные сборки.")
                .size(8).color(MUTED),
        ]
        .spacing(6)
        .width(Length::Fill);
        for instance in &java_cape_instances {
            let active = app.mod_target_instance.as_deref() == Some(instance.id.0.as_str());
            let label = format!(
                "{} · {} · {}",
                instance.name,
                instance.game_version,
                loader_label(instance.loader),
            );
            instance_choices = instance_choices.push(
                button(text(label).size(9).color(if active { CYAN } else { TEXT }))
                    .on_press(Message::SelectCapeGameInstance(instance.id.0.clone()))
                    .padding([8, 10])
                    .width(Length::Fill)
                    .style(move |theme, status| {
                        let mut style = button::secondary(theme, status);
                        style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
                        style.text_color = if active { CYAN } else { TEXT };
                        style.border = Border::default().rounded(9).width(1)
                            .color(if active { EDGE_BRIGHT } else { EDGE });
                        style
                    }),
            );
        }
        let install_control: Element<'_, Message> = if app.cape_mod_installing {
            status_chip("УСТАНОВКА CUSTOM CAPES…", CYAN_DARK, CYAN).into()
        } else {
            primary_button("Установить Custom Capes в эту сборку", Message::InstallCapeGameMod).into()
        };
        container(
            column![
                instance_choices,
                install_control,
                text("После установки запусти выбранную сборку, открой меню Custom Capes и импортируй скопированный ниже PNG/GIF. Другим игрокам тоже понадобится этот мод, чтобы видеть плащи.")
                    .size(8).color(SUBTLE),
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    };

    let horizon_offline_available = app.data.instances.iter()
        .any(|instance| instance.platform == GamePlatform::HorizonOffline);
    let selected_account_is_offline = wardrobe_account(app)
        .is_some_and(|account| account.kind == AccountKind::Offline);

    let horizon_cape_panel: Element<'_, Message> = if !horizon_offline_available {
        container(
            column![
                text("ОТРИСОВКА В HORIZON OFFLINE").size(9).color(CYAN),
                text("GlowstoneCL передаёт активный PNG-плащ в нативный рендерер Horizon Offline. Создай сборку Horizon Offline, чтобы использовать эту функцию.")
                    .size(9).color(MUTED),
                primary_button("Перейти к сборкам", Message::Navigate(Page::Instances)),
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    } else if !selected_account_is_offline {
        container(
            column![
                text("ОТРИСОВКА В HORIZON OFFLINE").size(9).color(CYAN),
                text("Horizon Offline использует локальный offline-аккаунт. Выбери такой аккаунт в переключателе выше — тогда активный плащ будет передан игре при запуске.")
                    .size(9).color(MUTED),
                primary_button("Перейти к аккаунтам", Message::Navigate(Page::Accounts)),
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    } else if app.capes_active_id.is_none() {
        let activate_selected: Element<'_, Message> = if let Some(id) = app.capes_selected_id.clone() {
            primary_button("Надеть выбранный плащ", Message::ActivateCape(id)).into()
        } else {
            Space::new().height(0).into()
        };
        container(
            column![
                text("ОТРИСОВКА В HORIZON OFFLINE").size(9).color(CYAN),
                text("Сначала выбери плащ в коллекции и сделай его активным кнопкой «Надеть».")
                    .size(9).color(MUTED),
                activate_selected,
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    } else {
        container(
            column![
                row![
                    text("HORIZON OFFLINE · НАТИВНЫЙ РЕНДЕРЕР").size(9).color(CYAN),
                    Space::new().width(Length::Fill),
                    status_chip("ГОТОВ К ЗАПУСКУ", CYAN_DARK, CYAN),
                ]
                .align_y(Alignment::Center),
                text("При запуске Horizon Offline GlowstoneCL готовит стандартный PNG 64×32 и передаёт его через HORIZON_OFFLINE_CAPE. Horizon сам рисует плащ на персонаже со своей физикой, наклоном и колыханием.")
                    .size(9).color(TEXT),
                text("Ограничение: Horizon сейчас получает первый кадр GIF как статичный PNG. Для анимации используй Java Custom Capes. Проверь, что в настройках игры включено отображение плаща (Skin Customization → Cape).")
                    .size(8).color(MUTED),
                text("Пока это локальный плащ offline-профиля: другие игроки не получают его автоматически.")
                    .size(8).color(SUBTLE),
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
        .into()
    };

    let cape_preview_panel: Element<'_, Message> =
        if let (Some(skin), Some(texture), Some(frame)) =
            (selected_skin, selected_skin_texture, current_cape_frame)
        {
            container(
                column![
                    row![
                        column![
                            text("ПРЕДПРОСМОТР НА ПЕРСОНАЖЕ").size(9).color(CYAN),
                            text(format!("Скин: {} · Плащ: {}", skin.name, app.capes_entries
                                .iter()
                                .find(|cape| Some(cape.id.as_str()) == app.capes_selected_id.as_deref())
                                .map(|cape| cape.name.as_str())
                                .unwrap_or("выбранный плащ")))
                                .size(10).color(TEXT),
                        ]
                        .spacing(4),
                        Space::new().width(Length::Fill),
                        status_chip(
                            if app.cape_preview_frames.len() > 1 { "GIF · АНИМАЦИЯ" } else { "PNG · СТАТИЧНЫЙ" },
                            CYAN_DARK,
                            CYAN,
                        ),
                    ]
                    .align_y(Alignment::Center),
                    canvas::Canvas::new(
                        crate::skin_preview::SkinPreview::new(
                            texture,
                            skin.model,
                            app.cape_preview_angle,
                        )
                        .with_walk_phase(app.wardrobe_walk_phase)
                        .with_cape(Some(frame)),
                    )
                    .width(Length::Fill)
                    .height(Length::Fixed(330.0)),
                    text("Модель вращается автоматически. Потяни её мышью, чтобы рассмотреть плащ со всех сторон.")
                        .size(9)
                        .color(MUTED),
                ]
                .spacing(8),
            )
            .padding(12)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
            .into()
        } else {
            let hint = if selected_skin.is_none() {
                "Сначала добавь или выбери скин в разделе «Гардероб», чтобы примерить на него плащ."
            } else if app.capes_selected_id.is_none() {
                "Выбери плащ из коллекции или импортируй PNG/GIF — он появится на модели."
            } else {
                "Не удалось загрузить кадры плаща для предпросмотра. Попробуй выбрать его ещё раз."
            };
            let action_button: Element<'_, Message> = if selected_skin.is_none() {
                primary_button("Открыть гардероб", Message::Navigate(Page::Wardrobe)).into()
            } else {
                Space::new().height(0).into()
            };
            container(
                column![
                    text("ПРЕДПРОСМОТР НА ПЕРСОНАЖЕ").size(9).color(CYAN),
                    text(hint).size(10).color(MUTED),
                    action_button,
                ]
                .spacing(8),
            )
            .padding(14)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
            .into()
        };

    let import_panel = container(
        column![
            row![
                icon("flag", PURPLE, 18.0),
                text("Добавить собственный плащ").size(14).color(TEXT),
                Space::new().width(Length::Fill),
                status_chip("PNG / GIF · ДО 1024×512 · 32 МБ", PANEL_LIGHT, MUTED),
            ]
            .align_y(Alignment::Center)
            .spacing(8),
            text("PNG и GIF сохраняются в исходном разрешении: от 64×32 до 1024×512 (2:1). GIF сохраняет длительность кадров; максимум 120 кадров, в зависимости от разрешения.")
                .size(9).color(MUTED),
            row![
                text_input("Название (необязательно, возьмём имя файла)", &app.cape_name)
                    .on_input(Message::CapeNameChanged)
                    .padding(10)
                    .size(10)
                    .width(Length::Fill),
                primary_button("Выбрать PNG / GIF", Message::PickCapeFile),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(9),
    )
    .padding(15)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE));

    let mut cape_list = column![].spacing(8).width(Length::Fill);
    if app.capes_entries.is_empty() {
        cape_list = cape_list.push(
            container(
                column![
                    icon("flag", SUBTLE, 24.0),
                    text("Плащей пока нет").size(12).color(TEXT),
                    text("Импортируй PNG или GIF, чтобы добавить первый плащ в гардероб.")
                        .size(9).color(MUTED),
                ]
                .spacing(7)
                .align_x(Alignment::Center),
            )
            .padding(22)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE)),
        );
    } else {
        for cape in &app.capes_entries {
            let is_active = app.capes_active_id.as_deref() == Some(cape.id.as_str());
            let is_selected = app.capes_selected_id.as_deref() == Some(cape.id.as_str());
            let detail = if cape.animated {
                format!("АНИМИРОВАННЫЙ GIF · {} КАДРОВ · {}×{}", cape.frame_count, cape.width, cape.height)
            } else {
                format!("СТАТИЧНЫЙ PNG · {}×{}", cape.width, cape.height)
            };
            let cape_id = cape.id.clone();
            cape_list = cape_list.push(
                container(
                    row![
                        container(icon("flag", if is_active { CYAN } else { PURPLE }, 20.0))
                            .width(42)
                            .height(42)
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                            .style(move |_| glass_style(
                                if is_active { CYAN_DARK } else { PANEL_LIGHT },
                                if is_selected { EDGE_BRIGHT } else { EDGE },
                            )),
                        column![
                            text(cape.name.clone()).size(12).color(TEXT),
                            text(detail).size(8).color(MUTED),
                        ]
                        .spacing(5),
                        Space::new().width(Length::Fill),
                        if is_active {
                            status_chip("АКТИВЕН", CYAN_DARK, CYAN)
                        } else {
                            status_chip("В КОЛЛЕКЦИИ", PANEL_LIGHT, MUTED)
                        },
                        quiet_button("Выбрать", Message::SelectCape(cape_id.clone())),
                        if is_active {
                            quiet_button("Удалить", Message::DeleteCape(cape_id.clone()))
                        } else {
                            primary_button("Надеть", Message::ActivateCape(cape_id.clone()))
                        },
                    ]
                    .align_y(Alignment::Center)
                    .spacing(10),
                )
                .padding(12)
                .width(Length::Fill)
                .style(move |_| glass_style(
                    if is_selected { CYAN_DARK } else { PANEL },
                    if is_selected { EDGE_BRIGHT } else { EDGE },
                )),
            );
        }
    }

    let selected_info: Option<Element<'_, Message>> = app.capes_selected_id.as_deref()
        .and_then(|id| app.capes_entries.iter().find(|cape| cape.id == id))
        .map(|cape| {
            let description = if cape.animated {
                format!("{} кадров · GIF · {}×{}", cape.frame_count, cape.width, cape.height)
            } else {
                format!("PNG · {}×{}", cape.width, cape.height)
            };
            container(
                row![
                    icon("check-circle", GREEN, 18.0),
                    column![
                        text(format!("Выбран: {}", cape.name)).size(11).color(TEXT),
                        text(description).size(8).color(MUTED),
                    ]
                    .spacing(4),
                    Space::new().width(Length::Fill),
                    quiet_button("Скопировать файл для игры", Message::CopyCapeSourcePath),
                    if app.capes_active_id.as_deref() == Some(cape.id.as_str()) {
                        status_chip("АКТИВЕН", CYAN_DARK, CYAN)
                    } else {
                        primary_button("Сделать активным", Message::ActivateCape(cape.id.clone()))
                    },
                ]
                .align_y(Alignment::Center)
                .spacing(10),
            )
            .padding(12)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL_LIGHT, EDGE))
            .into()
        });

    let notice_info: Option<Element<'_, Message>> = app.notice.as_ref().map(|notice| {
        container(text(notice.clone()).size(9).color(TEXT))
            .padding(10)
            .width(Length::Fill)
            .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
            .into()
    });

    column![
        section_header("GLOWSTONE CAPES", "Собственные плащи для Minecraft Java и Horizon."),
        account_picker,
        cape_game_mod_panel,
        horizon_cape_panel,
        cape_preview_panel,
        import_panel,
        if let Some(notice) = notice_info {
            notice
        } else {
            Space::new().height(0).into()
        },
        text("МОЯ КОЛЛЕКЦИЯ").size(9).color(CYAN),
        cape_list,
        if let Some(info) = selected_info {
            info
        } else {
            Space::new().height(0).into()
        },
        text("Java: клиентский Custom Capes (анимация и обмен между пользователями мода). Horizon Offline: встроенный рендерер (пока только первый кадр GIF, без автоматической синхронизации с другими игроками). Официальный Horizon с Microsoft-профилем пока не принимает локальный плащ GlowstoneCL.")
            .size(8).color(SUBTLE),
    ]
    .spacing(12)
    .width(Length::Fill)
    .into()
}

fn wardrobe_page(app: &App) -> Element<'_, Message> {
    let mut account_picker = row![].spacing(8).width(Length::Fill);
    let accounts: Vec<_> = app.data.accounts.iter().collect();

    if accounts.is_empty() {
        return column![
            section_header("ГАРДЕРОБ", "Скины для offline- и Microsoft-аккаунтов."),
            container(
                column![
                    icon("user", PURPLE, 28.0),
                    text("Нет игровых аккаунтов").size(14).color(TEXT),
                    text("Добавь offline-профиль или войди через Microsoft в разделе «Аккаунты».")
                        .size(10)
                        .color(MUTED),
                    primary_button("Перейти к аккаунтам", Message::Navigate(Page::Accounts)),
                ]
                .spacing(10)
                .align_x(Alignment::Center),
            )
            .padding(22)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE)),
        ]
        .spacing(14)
        .into();
    }

    for account in &accounts {
        let active = app.wardrobe_account_id.as_deref() == Some(account.id.as_str());
        let label = format!("{} · {}", account.name, account.kind.label());
        account_picker = account_picker.push(
            button(text(label).size(10).color(if active { CYAN } else { TEXT }))
                .on_press(Message::SelectWardrobeAccount(account.id.clone()))
                .padding([9, 13])
                .style(move |theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
                    style.text_color = if active { CYAN } else { TEXT };
                    style.border = Border::default().rounded(10).width(1)
                        .color(if active { EDGE_BRIGHT } else { EDGE });
                    style
                }),
        );
    }

    let Some(account) = wardrobe_account(app) else {
        return column![
            section_header("ГАРДЕРОБ", "Скины для offline- и Microsoft-аккаунтов."),
            text("Выбери игровой аккаунт.").size(11).color(MUTED),
            account_picker,
        ]
        .spacing(12)
        .into();
    };
    let import_panel = container(
        column![
            row![
                icon("image", PURPLE, 18.0),
                text("Импортировать скин").size(14).color(TEXT),
                Space::new().width(Length::Fill),
                status_chip("PNG · ДО 2 МБ", PANEL_LIGHT, MUTED),
            ]
            .align_y(Alignment::Center)
            .spacing(8),
            text(if account.kind == AccountKind::Microsoft {
                "Для Microsoft-аккаунта скин можно отправить в официальный профиль Minecraft."
            } else {
                "Для Java GlowstoneCL применяет скин через Java-agent прямо в обычном клиенте — без Fabric/Forge-модов. Horizon Offline поддерживает скин встроенно."
            })
                .size(9)
                .color(MUTED),
            text_input("Название (необязательно, возьмём имя файла)", &app.skin_name)
                .on_input(Message::SkinNameChanged)
                .padding(10)
                .size(10),
            row![
                choice_button("Steve · Classic", app.skin_model == store::SkinModel::Classic,
                    Message::SkinModelChanged(store::SkinModel::Classic)),
                choice_button("Alex · Slim", app.skin_model == store::SkinModel::Slim,
                    Message::SkinModelChanged(store::SkinModel::Slim)),
                Space::new().width(Length::Fill),
                primary_button("Выбрать PNG", Message::PickSkinFile),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(9),
    )
    .padding(15)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE));

    let selected_skin = app.wardrobe_selected_skin_id.as_deref()
        .and_then(|id| app.wardrobe_skins.iter().find(|skin| skin.id == id));
    let preview_panel: Element<'_, Message> = if let (Some(texture), Some(skin)) =
        (app.wardrobe_preview.as_ref(), selected_skin) {
        container(
            column![
                row![
                    text("3D-ПРЕДПРОСМОТР · ПОТЯНИ ЛКМ, ЧТОБЫ ВРАЩАТЬ").size(9).color(CYAN),
                    Space::new().width(Length::Fill),
                    text(skin.model.label()).size(9).color(MUTED),
                ].align_y(Alignment::Center),
                canvas::Canvas::new(crate::skin_preview::SkinPreview::new(
                    texture.clone(), skin.model, app.wardrobe_angle,
                ).with_walk_phase(app.wardrobe_walk_phase))
                    .width(Length::Fill)
                    .height(Length::Fixed(330.0)),
                row![
                    quiet_button("⟲ Влево", Message::RotateSkinPreview(-0.45)),
                    quiet_button("Вправо ⟳", Message::RotateSkinPreview(0.45)),
                    Space::new().width(Length::Fill),
                    text("Поворот модели").size(8).color(SUBTLE),
                ].align_y(Alignment::Center).spacing(8),
            ].spacing(8),
        )
        .padding(12)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    } else {
        container(
            column![
                text("3D-предпросмотр").size(11).color(TEXT),
                text("Выбери импортированный скин, чтобы увидеть модель персонажа.")
                    .size(9).color(MUTED),
            ].spacing(6),
        ).padding(14).width(Length::Fill).style(|_| glass_style(PANEL, EDGE)).into()
    };

    let active_preview: Element<'_, Message> = if let Some(active_id) = app.wardrobe_active_skin_id.as_deref() {
        if let Some(skin) = app.wardrobe_skins.iter().find(|skin| skin.id == active_id) {
            if let Some(texture) = app.wardrobe_skin_previews.get(active_id).cloned() {
                container(
                    row![
                        canvas::Canvas::new(crate::skin_preview::SkinPreview::new(
                            texture, skin.model, 0.0,
                        ).with_walk_phase(app.wardrobe_walk_phase))
                            .width(Length::Fixed(104.0))
                            .height(Length::Fixed(132.0)),
                        column![
                            text("АКТИВНЫЙ СКИН").size(8).color(CYAN),
                            text(skin.name.clone()).size(14).color(TEXT),
                            text(skin.model.label()).size(9).color(MUTED),
                            text(if skin.legacy { "Legacy PNG · 64×32" } else { "PNG · 64×64" })
                                .size(8).color(SUBTLE),
                        ]
                        .spacing(6),
                        Space::new().width(Length::Fill),
                        status_chip("ВЫБРАН", CYAN_DARK, CYAN),
                    ]
                    .align_y(Alignment::Center)
                    .spacing(12),
                )
                .padding(12)
                .width(Length::Fill)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
                .into()
            } else {
                Space::new().height(0).into()
            }
        } else {
            Space::new().height(0).into()
        }
    } else {
        container(
            column![
                icon("image", SUBTLE, 24.0),
                text("Гардероб пока пуст").size(12).color(TEXT),
                text("Добавь PNG-файл, чтобы сохранить первый скин для этого аккаунта.")
                    .size(9).color(MUTED),
            ]
            .spacing(7)
            .align_x(Alignment::Center),
        )
        .padding(18)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    };

    let mut skin_list = column![
        row![
            column![
                text("Сохранённые скины").size(14).color(TEXT),
                text(format!("{} скинов в локальной коллекции", app.wardrobe_skins.len()))
                    .size(9).color(MUTED),
            ]
            .spacing(3),
            Space::new().width(Length::Fill),
            if app.wardrobe_selected_skin_id.is_some() {
                quiet_button("Переименовать", Message::RenameSelectedSkin)
            } else {
                status_chip("НЕТ ВЫБОРА", PANEL_LIGHT, MUTED)
            },
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(9)
    .width(Length::Fill);

    if app.wardrobe_skins.is_empty() {
        skin_list = skin_list.push(
            container(text("Здесь появятся импортированные скины.").size(10).color(MUTED))
                .padding(14)
                .width(Length::Fill)
                .style(|_| glass_style(PANEL, EDGE)),
        );
    } else {
        for skin in &app.wardrobe_skins {
            let skin_id = skin.id.clone();
            let active = app.wardrobe_active_skin_id.as_deref() == Some(skin.id.as_str());
            let selected = app.wardrobe_selected_skin_id.as_deref() == Some(skin.id.as_str());
            let preview = app.wardrobe_skin_previews.get(&skin.id).cloned()
                .map(|texture| canvas::Canvas::new(crate::skin_preview::SkinPreview::new(
                    texture, skin.model, 0.0,
                ))
                    .width(Length::Fixed(76.0))
                    .height(Length::Fixed(76.0)));
            let preview_element: Element<'_, Message> = match preview {
                Some(view) => view.into(),
                None => icon("image", SUBTLE, 22.0),
            };
            skin_list = skin_list.push(
                container(
                    row![
                        container(preview_element)
                            .width(84)
                            .height(84)
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                            .style(|_| glass_style(PANEL_LIGHT, EDGE)),
                        column![
                            text(skin.name.clone()).size(11).color(TEXT),
                            text(skin.model.label()).size(8).color(MUTED),
                            text(if skin.legacy { "64×32 · legacy" } else { "64×64" })
                                .size(8).color(SUBTLE),
                            row![
                                quiet_button("Выбрать", Message::SelectSkin(skin_id.clone())),
                                if active {
                                    status_chip("АКТИВЕН", CYAN_DARK, CYAN)
                                } else {
                                    quiet_button("Сделать активным", Message::ActivateSkin(skin_id.clone()))
                                },
                                quiet_button(
                                    if account.kind == AccountKind::Microsoft {
                                        "Применить в Minecraft"
                                    } else {
                                        "Применить для игры"
                                    },
                                    Message::ApplySkin(skin_id.clone()),
                                ),
                            ]
                            .spacing(6),
                            row![
                                quiet_button("Steve", Message::SetSkinModel(skin_id.clone(), store::SkinModel::Classic)),
                                quiet_button("Alex", Message::SetSkinModel(skin_id.clone(), store::SkinModel::Slim)),
                                button(icon("trash", RED, 13.0))
                                    .on_press(Message::DeleteSkin(skin_id.clone()))
                                    .padding(8)
                                    .style(button::text),
                            ]
                            .spacing(6),
                        ]
                        .spacing(5),
                        Space::new().width(Length::Fill),
                        if selected { icon("check-circle", CYAN, 16.0) } else { Space::new().width(0).into() },
                    ]
                    .align_y(Alignment::Center)
                    .spacing(12),
                )
                .padding(10)
                .width(Length::Fill)
                .style(move |_| glass_style(
                    if selected { Color::from_rgba(0.30, 0.25, 0.16, 0.72) } else { PANEL },
                    if selected { EDGE_BRIGHT } else { EDGE },
                )),
            );
        }
    }

    column![
        section_header("ГАРДЕРОБ", format!("Персональные скины · {} · {}", account.name, account.kind.label())),
        account_picker,
        import_panel,
        preview_panel,
        active_preview,
        text_input("Новое название для выбранного скина", &app.rename_skin_name)
            .on_input(Message::RenameNameChanged)
            .padding(9)
            .size(10),
        skin_list,
        text(if account.kind == AccountKind::Microsoft {
            "Для Microsoft выбранный скин отправляется в официальный профиль Minecraft Services."
        } else {
            "Для Java используется OfflineSkinInjector — отдельный Java-agent, а не Minecraft-мод; он работает с Vanilla и загрузчиками, не добавляя файлы в mods. Поддержка старых и новых версий зависит от authlib игры (1.6.2 и старше не поддерживаются). Horizon Offline применяет скин встроенным механизмом."
        })
            .size(8)
            .color(SUBTLE),
    ]
    .spacing(12)
    .width(Length::Fill)
    .into()
}

fn accounts_page(app: &App) -> Element<'_, Message> {
    let offline_form = container(
        column![
            row![
                icon("user", PURPLE, 18.0),
                text("Локальный offline-профиль").size(14).color(TEXT),
            ]
            .spacing(9)
            .align_y(Alignment::Center),
            text("Для одиночной игры, offline-серверов и Horizon Offline. Не даёт доступ к официальным online-серверам.")
                .size(9)
                .color(MUTED),
            row![
                text_input("Игровой ник (3–16 символов)", &app.offline_name)
                    .on_input(Message::OfflineNameChanged)
                    .padding(10)
                    .size(10)
                    .width(Length::Fill),
                primary_button("Добавить", Message::AddOfflineAccount),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(10),
    )
    .padding(16)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE));

    let microsoft_form = container(
        column![
            row![
                icon("microsoft", CYAN, 18.0),
                text("Microsoft account").size(14).color(TEXT),
                Space::new().width(Length::Fill),
                status_chip("ОФИЦИАЛЬНЫЙ ВХОД", CYAN_DARK, CYAN),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text("Нажми вход — откроется браузер Microsoft с готовым запросом. По умолчанию используется официальный Client ID Minecraft Launcher; свой Client ID можно указать дополнительно.")
                .size(9)
                .color(MUTED),
            text("Дополнительный Microsoft Client ID (необязательно)").size(9).color(MUTED),
            row![
                text_input("Оставь пустым для официального входа", &app.client_id)
                    .on_input(Message::MicrosoftClientIdChanged)
                    .padding(10)
                    .size(10)
                    .width(Length::Fill),
                quiet_button("Сохранить", Message::SaveMicrosoftClientId),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                primary_button(
                    if app.auth_busy { "Подключение..." } else { "Войти через Microsoft" },
                    Message::StartMicrosoftLogin,
                ),
                if app.auth_busy {
                    icon("loader", CYAN, 16.0)
                } else {
                    icon("shield", GREEN, 16.0)
                },
            ]
            .spacing(9)
            .align_y(Alignment::Center),
            microsoft_device_code(app),
            text("Свой Client ID — только для дополнительной конфигурации. Client Secret GlowstoneCL не использует и не запрашивает.")
                .size(8)
                .color(SUBTLE),
        ]
        .spacing(10),
    )
    .padding(16)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE));

    let mut account_list = column![
        row![
            column![
                text("Добавленные аккаунты").size(15).color(TEXT),
                text(format!("{} профилей", app.data.accounts.len())).size(9).color(MUTED),
            ]
            .spacing(2),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(9)
    .width(Length::Fill);

    if app.data.accounts.is_empty() {
        account_list = account_list.push(
            container(
                column![
                    icon("user", SUBTLE, 26.0),
                    text("Аккаунтов пока нет").size(12).color(TEXT),
                    text("Добавь offline-профиль или войди через Microsoft.")
                        .size(9)
                        .color(MUTED),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .padding(20)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE)),
        );
    } else {
        for account in &app.data.accounts {
            let selected = app.data.settings.selected_account_id.as_deref() == Some(account.id.as_str());
            account_list = account_list.push(account_card(account, selected));
        }
    }

    column![microsoft_form, offline_form, account_list]
        .spacing(14)
        .width(Length::Fill)
        .into()
}

fn microsoft_device_code(app: &App) -> Element<'_, Message> {
    let Some(prompt) = &app.device_code else {
        return Space::new().height(0).into();
    };

    container(
        column![
            text("Подтверди вход").size(12).color(TEXT),
            text(&prompt.message).size(9).color(MUTED),
            text(&prompt.user_code).size(26).color(CYAN),
            row![
                quiet_button("Открыть страницу Microsoft ещё раз", Message::OpenMicrosoftVerification),
                if app.auth_busy {
                    status_chip("ОЖИДАНИЕ ПОДТВЕРЖДЕНИЯ", PANEL_LIGHT, CYAN)
                } else {
                    quiet_button("Повторить проверку", Message::PollMicrosoftLogin)
                },
            ]
            .spacing(8),
            text(&prompt.verification_uri).size(9).color(CYAN),
        ]
        .spacing(8)
        .align_x(Alignment::Start),
    )
    .padding(14)
    .width(Length::Fill)
    .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
    .into()
}

fn account_card(account: &AccountProfile, selected: bool) -> Element<'static, Message> {
    let (kind_label, accent) = match account.kind {
        AccountKind::Offline => ("OFFLINE", PURPLE),
        AccountKind::Microsoft => ("MICROSOFT", CYAN),
    };
    let id = account.id.clone();

    container(
        row![
            container(icon("user", accent, 18.0))
                .width(42)
                .height(42)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| glass_style(
                    Color::from_rgba(accent.r, accent.g, accent.b, 0.14),
                    EDGE,
                )),
            column![
                text(account.name.clone()).size(11).color(TEXT),
                text(format!("{} · {}", kind_label, account.uuid)).size(8).color(MUTED),
            ]
            .spacing(4),
            Space::new().width(Length::Fill),
            if selected {
                status_chip("АКТИВЕН", CYAN_DARK, CYAN)
            } else {
                quiet_button("Выбрать", Message::SelectAccount(id.clone()))
            },
            button(icon("trash", RED, 14.0))
                .on_press(Message::DeleteAccount(id))
                .width(34)
                .height(34)
                .style(button::text),
        ]
        .align_y(Alignment::Center)
        .spacing(10),
    )
    .padding(12)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE))
    .into()
}

fn update_notes_panel(app: &App) -> Element<'_, Message> {
    let mut entries = column![].spacing(8);
    if app.updates_busy {
        entries = entries.push(text("Проверяю историю изменений на GitHub…").size(9).color(MUTED));
    } else if let Some(error) = &app.updates_error {
        entries = entries.push(text(error.clone()).size(9).color(RED));
    } else if app.updates.is_empty() {
        entries = entries.push(text("Нажми «Проверить изменения», чтобы получить последние записи из GitHub.").size(9).color(MUTED));
    } else {
        for entry in app.updates.iter().take(8) {
            entries = entries.push(
                row![
                    icon("git-commit", CYAN, 13.0),
                    column![
                        text(entry.message.clone()).size(9).color(TEXT),
                        text(entry.date.chars().take(10).collect::<String>()).size(7).color(SUBTLE),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    quiet_button("GitHub", Message::OpenUpdate(entry.url.clone())),
                ]
                .align_y(Alignment::Center)
                .spacing(9),
            );
        }
    }

    container(
        column![
            row![
                column![
                    text("ЖУРНАЛ ИЗМЕНЕНИЙ").size(9).color(CYAN),
                    text("Что нового в GlowstoneCL").size(13).color(TEXT),
                ]
                .spacing(4),
                Space::new().width(Length::Fill),
                primary_button("Проверить изменения", Message::CheckUpdates),
                quiet_button("Релизы", Message::OpenGithubReleases),
            ]
            .align_y(Alignment::Center)
            .spacing(8),
            text("Показываются последние коммиты ветки разработки. Автоматическая установка бинарных обновлений появится после публикации подписанных релизов.")
                .size(8)
                .color(MUTED),
            entries,
        ]
        .spacing(10),
    )
    .padding(15)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE))
    .into()
}

fn preference_panel<'a>(title: &'static str, description: &'static str, content: Element<'a, Message>) -> Element<'a, Message> {
    container(
        column![
            text(title).size(12).color(TEXT),
            text(description).size(8).color(MUTED),
            content,
        ]
        .spacing(8),
    )
    .padding(15)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE))
    .into()
}

fn background_preferences(app: &App) -> Element<'_, Message> {
    let mut gallery = column![].spacing(7);
    if app.background_presets.is_empty() {
        gallery = gallery.push(
            text("Пока нет встроенных обоев. Добавь PNG/JPG/WebP в assets/backgrounds — они появятся здесь после перезапуска.")
                .size(8)
                .color(SUBTLE),
        );
    } else {
        let mut choices = column![].spacing(7);
        for path in &app.background_presets {
            let label = path.file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or("Wallpaper")
                .to_owned();
            choices = choices.push(
                button(text(label).size(8).color(TEXT))
                    .on_press(Message::SetBackgroundPreset(path.to_string_lossy().into_owned()))
                    .padding([8, 11])
                    .style(|theme, status| {
                        let mut style = button::secondary(theme, status);
                        style.background = Some(Color::from_rgba(0.92, 0.94, 0.98, 0.08).into());
                        style.text_color = TEXT;
                        style.border = Border::default().rounded(10).width(1).color(EDGE);
                        style
                    }),
            );
        }
        gallery = gallery.push(choices);
    }

    preference_panel(
        "ФОН И ОБОИ",
        "Выбери собственное изображение или один из встроенных пресетов. Предустановленные обои загружаются из assets/backgrounds.",
        column![
            row![
                primary_button("Выбрать изображение", Message::PickBackground),
                quiet_button("Сбросить фон", Message::ResetBackground),
            ]
            .spacing(8),
            if let Some(path) = app.data.settings.background_image.as_ref() {
                text(format!("Текущий фон: {path}")).size(8).color(SUBTLE)
            } else {
                text("Текущий фон: стандартный GlowstoneCL").size(8).color(SUBTLE)
            },
            gallery,
        ]
        .spacing(8)
        .into(),
    )
}

fn settings_page(app: &App) -> Element<'_, Message> {
    let discord_rpc_configured = !crate::discord::application_id().is_empty();
    let data_path = if cfg!(target_os = "linux") {
        "~/.local/share/GlowstoneCL/state.json"
    } else {
        "User data directory / GlowstoneCL / state.json"
    };

    column![
        settings_card("ВНЕШНИЙ ВИД", "Шрифт Monocraft", "Встроенный пиксельный моноширинный шрифт в стиле Minecraft. Включён в приложение и одинаково работает на Linux и Windows (лицензия SIL OFL 1.1)."),
        settings_card("LINUX DISPLAY", "Нативный Wayland и X11", "GlowstoneCL поддерживает оба backend. В Wayland-сессии можно запускать приложение напрямую через Wayland без XWayland."),
        settings_card("ХРАНЕНИЕ", "Профили и сборки", data_path),
        settings_card("БЕЗОПАСНОСТЬ", "Microsoft refresh token", "Токены сохраняются через системное хранилище паролей. Если Secret Service недоступен, приложение покажет предупреждение."),
        java_preferences(app),
        background_preferences(app),
        preference_panel(
            "ПРОИЗВОДИТЕЛЬНОСТЬ И ИНТЕРФЕЙС",
            "Анимации включаются только при переходах и в активном 3D-гардеробе. Постоянного 20 FPS таймера перерисовки больше нет.",
            column![
                row![
                    choice_button("Анимации включены", app.data.settings.animations_enabled, Message::ToggleAnimations(true)),
                    choice_button("Анимации выключены", !app.data.settings.animations_enabled, Message::ToggleAnimations(false)),
                ].spacing(7),
                row![
                    choice_button("Звук наведения включён", app.data.settings.hover_sounds_enabled, Message::ToggleHoverSounds(true)),
                    choice_button("Звук наведения выключен", !app.data.settings.hover_sounds_enabled, Message::ToggleHoverSounds(false)),
                ].spacing(7),
                row![
                    choice_button("Сворачивать в трей при запуске", app.data.settings.minimize_to_tray_on_launch, Message::ToggleMinimizeToTray(true)),
                    choice_button("Оставлять окно открытым", !app.data.settings.minimize_to_tray_on_launch, Message::ToggleMinimizeToTray(false)),
                ].spacing(7),
            ].spacing(8).into(),
        ),
        preference_panel(
            "ЯЗЫК",
            "Выбор сохраняется в профиле приложения. Сейчас доступны русская и английская локали; перевод отдельных экранов ещё расширяется.",
            row![
                choice_button("Русский", app.data.settings.language != "en", Message::SetLanguage("ru".to_owned())),
                choice_button("English", app.data.settings.language == "en", Message::SetLanguage("en".to_owned())),
            ]
            .spacing(8)
            .into(),
        ),
        preference_panel(
            "ДИАГНОСТИКА И ПРИВАТНОСТЬ",
            "При включении ошибки запуска и лаунчера сохраняются локально в diagnostics/errors.log. Ничего не отправляется по сети; удалённый сервер телеметрии ещё не подключён.",
            row![
                choice_button("Включена", app.data.settings.telemetry_enabled, Message::ToggleTelemetry(true)),
                choice_button("Выключена", !app.data.settings.telemetry_enabled, Message::ToggleTelemetry(false)),
            ]
            .spacing(8)
            .into(),
        ),
        preference_panel(
            "DISCORD RICH PRESENCE",
            "GlowstoneCL будет использовать один общий Application ID, встроенный в сборку лаунчера. Каждый пользователь просто включает RPC — создавать собственное Discord-приложение и вводить ID не нужно. Нужен запущенный desktop Discord.",
            column![
                row![
                    choice_button(
                        "Включить",
                        discord_rpc_configured && app.data.settings.discord_rpc_enabled,
                        Message::ToggleDiscordRpc(true),
                    ),
                    choice_button(
                        "Выключить",
                        !discord_rpc_configured || !app.data.settings.discord_rpc_enabled,
                        Message::ToggleDiscordRpc(false),
                    ),
                    Space::new().width(Length::Fill),
                    text(app.discord_rpc_status.clone()).size(8).color(MUTED),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
                row![
                    quiet_button("Общее приложение", Message::OpenDiscordDeveloperPortal),
                    quiet_button("Проверить IPC", Message::CheckDiscordDiagnostics),
                ].spacing(8).align_y(Alignment::Center),
                text(app.discord_diagnostics.clone()).size(8).color(SUBTLE),
            ]
            .spacing(8)
            .into(),
        ),
        preference_panel(
            "ОБНОВЛЕНИЯ",
            "Проверяй новые изменения и управляй показом журнала в разделе «Новости». До публикации release-архивов обновление доступно через GitHub.",
            column![
                row![
                    choice_button(
                        "Показывать журнал в новостях",
                        app.data.settings.show_update_notes,
                        Message::ToggleUpdateNotes(!app.data.settings.show_update_notes),
                    ),
                    Space::new().width(Length::Fill),
                    primary_button("Проверить обновления", Message::CheckUpdates),
                    quiet_button("GitHub Releases", Message::OpenGithubReleases),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                update_notes_panel(app),
            ]
            .spacing(8)
            .into(),
        ),
        container(
            column![
                text("Данные сейчас").size(12).color(TEXT),
                text(format!("{} сборок", app.data.instances.len())).size(10).color(MUTED),
                text(format!("{} аккаунтов", app.data.accounts.len())).size(10).color(MUTED),
            ]
            .spacing(6),
        )
        .padding(16)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE)),
    ]
    .spacing(12)
    .into()
}

fn java_preferences(app: &App) -> Element<'_, Message> {
    let source = app.data.settings.java_runtime_source;
    let custom_java_path: Element<'_, Message> = if source == store::JavaRuntimeSource::Custom {
        row![
            text_input(
                "Путь к java (например /usr/lib/jvm/.../bin/java)",
                &app.data.settings.java_default_path,
            )
            .on_input(Message::JavaDefaultPathChanged)
            .padding(9)
            .size(9)
            .width(Length::Fill),
            quiet_button("Обзор", Message::PickDefaultJava),
        ]
        .spacing(8)
        .into()
    } else {
        text("Локальная Java не выбрана. При необходимости путь можно задать отдельно в настройках конкретной сборки.")
            .size(8)
            .color(MUTED)
            .into()
    };

    preference_panel(
        "JAVA RUNTIME",
        "Источник Java применяется ко всем сборкам без собственного пути. RAM и JVM defaults копируются в новые сборки; существующие сборки можно настроить отдельно.",
        column![
            text("ВЫБЕРИ ПОСТАВЩИКА JAVA").size(8).color(CYAN),
            column![
                java_provider_choice(
                    "Mojang Runtime",
                    "Стандартная Java от Mojang · запасной вариант Azul",
                    "MC",
                    Color::from_rgb8(91, 174, 123),
                    source == store::JavaRuntimeSource::Mojang,
                    Message::JavaRuntimeSourceChanged(store::JavaRuntimeSource::Mojang),
                ),
                java_provider_choice(
                    "Eclipse Temurin",
                    "OpenJDK от проекта Adoptium",
                    "T",
                    Color::from_rgb8(89, 158, 220),
                    source == store::JavaRuntimeSource::Temurin,
                    Message::JavaRuntimeSourceChanged(store::JavaRuntimeSource::Temurin),
                ),
                java_provider_choice(
                    "Azul Zulu",
                    "Сборки OpenJDK от Azul",
                    "Z",
                    Color::from_rgb8(75, 153, 222),
                    source == store::JavaRuntimeSource::Zulu,
                    Message::JavaRuntimeSourceChanged(store::JavaRuntimeSource::Zulu),
                ),
                java_provider_choice(
                    "Amazon Corretto",
                    "Дистрибутив OpenJDK от Amazon",
                    "A",
                    Color::from_rgb8(225, 160, 88),
                    source == store::JavaRuntimeSource::Corretto,
                    Message::JavaRuntimeSourceChanged(store::JavaRuntimeSource::Corretto),
                ),
                java_provider_choice(
                    "BellSoft Liberica",
                    "OpenJDK с вариантами JRE и JDK",
                    "L",
                    Color::from_rgb8(103, 176, 142),
                    source == store::JavaRuntimeSource::Liberica,
                    Message::JavaRuntimeSourceChanged(store::JavaRuntimeSource::Liberica),
                ),
                java_provider_choice(
                    "Microsoft OpenJDK",
                    "Сборка OpenJDK от Microsoft",
                    "MS",
                    Color::from_rgb8(100, 158, 218),
                    source == store::JavaRuntimeSource::Microsoft,
                    Message::JavaRuntimeSourceChanged(store::JavaRuntimeSource::Microsoft),
                ),
                java_provider_choice(
                    "Собственная Java",
                    "Указать путь к уже установленному runtime",
                    "J",
                    Color::from_rgb8(177, 184, 194),
                    source == store::JavaRuntimeSource::Custom,
                    Message::JavaRuntimeSourceChanged(store::JavaRuntimeSource::Custom),
                ),
            ]
            .spacing(7),
            text("Temurin — сборка Eclipse Adoptium. Остальные поставщики загружаются через Foojay Disco API с выбором нужной версии Java и архитектуры. Архив проверяется по SHA-256 перед установкой в кеш GlowstoneCL.")
                .size(8)
                .color(MUTED),
            custom_java_path,
            text("ПАМЯТЬ ДЛЯ НОВЫХ СБОРОК · ПУСТО = АВТОПОДБОР ПО ЗАГРУЗЧИКУ")
                .size(8)
                .color(CYAN),
            row![
                column![
                    text("Минимум").size(8).color(SUBTLE),
                    text_input("Авто", &app.data.settings.java_default_memory_min)
                        .on_input(Message::JavaDefaultMemoryMinChanged)
                        .padding(9)
                        .size(9),
                ]
                .spacing(4)
                .width(Length::Fill),
                column![
                    text("Максимум").size(8).color(SUBTLE),
                    text_input("Авто", &app.data.settings.java_default_memory_max)
                        .on_input(Message::JavaDefaultMemoryMaxChanged)
                        .padding(9)
                        .size(9),
                ]
                .spacing(4)
                .width(Length::Fill),
            ]
            .spacing(8),
            text("ОБЩИЕ JVM ARGUMENTS · РАЗДЕЛЯЙ АРГУМЕНТЫ ТОЧКОЙ С ЗАПЯТОЙ")
                .size(8)
                .color(CYAN),
            text_input(
                "-XX:+UseG1GC; -XX:+AlwaysPreTouch",
                &app.data.settings.java_default_jvm_args,
            )
            .on_input(Message::JavaDefaultJvmArgsChanged)
            .padding(9)
            .size(9)
            .width(Length::Fill),
            row![
                Space::new().width(Length::Fill),
                primary_button("Сохранить настройки Java", Message::SaveJavaDefaults),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(8)
        .into(),
    )
}

fn settings_card(
    eyebrow: &'static str,
    title: &'static str,
    description: &'static str,
) -> Element<'static, Message> {
    container(
        column![
            text(eyebrow).size(9).color(CYAN),
            text(title).size(14).color(TEXT),
            text(description).size(9).color(MUTED),
        ]
        .spacing(7),
    )
    .padding(16)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE))
    .into()
}


fn mod_icon_handle(handle: Option<image::Handle>, fallback: String) -> Element<'static, Message> {
    if let Some(handle) = handle {
        return image::Image::new(handle)
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(48.0))
            .content_fit(ContentFit::Cover)
            .border_radius(10.0)
            .into();
    }
    let letter = fallback.chars().next().unwrap_or('M').to_uppercase().to_string();
    container(text(letter).size(20).color(CYAN))
        .width(48)
        .height(48)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_| glass_style(CYAN_DARK, EDGE))
        .into()
}

fn mod_icon_handle_state(
    handle: Option<image::Handle>,
    fallback: String,
    enabled: bool,
) -> Element<'static, Message> {
    if enabled {
        return mod_icon_handle(handle, fallback);
    }
    let letter = fallback.chars().next().unwrap_or('M').to_uppercase().to_string();
    container(text(letter).size(20).color(SUBTLE))
        .width(48)
        .height(48)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_| glass_style(PANEL, DIVIDER))
        .into()
}

fn mod_icon_state(
    bytes: Option<Vec<u8>>,
    fallback: String,
    enabled: bool,
) -> Element<'static, Message> {
    if enabled {
        return mod_icon(bytes, fallback);
    }
    let letter = fallback.chars().next().unwrap_or('M').to_uppercase().to_string();
    container(text(letter).size(20).color(SUBTLE))
        .width(48)
        .height(48)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_| glass_style(PANEL, DIVIDER))
        .into()
}

fn mod_icon(bytes: Option<Vec<u8>>, fallback: String) -> Element<'static, Message> {
    if let Some(bytes) = bytes {
        return image::Image::new(image::Handle::from_bytes(bytes))
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(48.0))
            .content_fit(ContentFit::Cover)
            .border_radius(10.0)
            .into();
    }
    let letter = fallback.chars().next().unwrap_or('M').to_uppercase().to_string();
    container(text(letter).size(20).color(CYAN))
        .width(48)
        .height(48)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_| glass_style(CYAN_DARK, EDGE))
        .into()
}

fn catalog_page(app: &App) -> Element<'_, Message> {
    let tabs = row![
        source_tab("Horizon", app.mod_source == ModSource::Horizon, Message::SelectModSource(ModSource::Horizon)),
        source_tab("Modrinth", app.mod_source == ModSource::Modrinth, Message::SelectModSource(ModSource::Modrinth)),
    ]
    .spacing(8);

    let content: Element<'_, Message> = match app.mod_source {
        ModSource::Horizon => horizon_catalog_page(app),
        ModSource::Modrinth => java_catalog_page(app),
    };
    column![tabs, content]
        .spacing(12)
        .width(Length::Fill)
        .into()
}

fn source_tab(label: &'static str, active: bool, message: Message) -> Element<'static, Message> {
    button(text(label).size(10).color(if active { TEXT } else { MUTED }))
        .on_press(message)
        .padding([9, 16])
        .style(move |theme, status| {
            let mut style = button::secondary(theme, status);
            style.background = Some(if active {
                Color::from_rgba(0.34, 0.28, 0.18, 0.78)
            } else {
                Color::from_rgba(0.16, 0.18, 0.22, 0.78)
            }.into());
            style.text_color = if active { TEXT } else { MUTED };
            style.border = Border::default().rounded(12).width(1)
                .color(if active { EDGE_BRIGHT } else { EDGE });
            style
        })
        .into()
}

fn horizon_catalog_page(app: &App) -> Element<'_, Message> {
    let selected = app.mod_target_instance.as_deref()
        .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id));
    let mut targets = row![text("СБОРКА").size(9).color(MUTED)].spacing(7).align_y(Alignment::Center);
    let mut target_count = 0usize;
    for instance in app.data.instances.iter().filter(|item| {
        matches!(item.platform, GamePlatform::Horizon | GamePlatform::HorizonOffline)
    }) {
        target_count += 1;
        let active = app.mod_target_instance.as_deref() == Some(instance.id.0.as_str());
        let label = format!("{} · {} · {}", instance.name, instance.game_version, loader_label(instance.loader));
        targets = targets.push(
            button(text(label).size(9).color(if active { CYAN } else { TEXT }))
                .on_press(Message::ModTargetSelected(instance.id.0.clone()))
                .padding([8, 11])
                .style(move |theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
                    style.text_color = if active { CYAN } else { TEXT };
                    style.border = Border::default().rounded(9).width(1).color(if active { EDGE_BRIGHT } else { EDGE });
                    style
                })
        );
    }

    let current_profile = selected.map(|item| format!(
        "{} · Minecraft {} · {}",
        item.name, item.game_version, loader_label(item.loader)
    )).unwrap_or_else(|| "Сборка не выбрана".to_owned());

    let mut installed_list = column![].spacing(7);
    if app.horizon_installed_mods.is_empty() {
        installed_list = installed_list.push(
            text("В этой сборке пока нет Horizon-модов, установленных через GlowstoneCL.")
                .size(9).color(SUBTLE)
        );
    } else {
        for item in &app.horizon_installed_mods {
            let target_id = app.mod_target_instance.clone().unwrap_or_default();
            let project_id = item.id.clone();
            let enabled = item.enabled;
            let main_color = if enabled { TEXT } else { SUBTLE };
            let secondary_color = if enabled { MUTED } else { SUBTLE };
            installed_list = installed_list.push(
                container(
                    row![
                        mod_icon_state(item.icon_data.clone(), item.name.clone(), enabled),
                        column![
                            text(item.name.clone()).size(10).color(main_color),
                            text(format!("{} · {}", item.version, item.file_name)).size(8).color(secondary_color),
                            text(if enabled { "ВКЛЮЧЁН · HORIZON CONTENT" } else { "ОТКЛЮЧЁН · HORIZON CONTENT" })
                                .size(7).color(if enabled { GREEN } else { SUBTLE }),
                        ].spacing(3),
                        Space::new().width(Length::Fill),
                        toggler(enabled)
                            .size(19.0)
                            .on_toggle({
                                let target_id = target_id.clone();
                                let project_id = project_id.clone();
                                move |next| Message::SetHorizonModEnabled(target_id.clone(), project_id.clone(), next)
                            }),
                        quiet_button("Удалить", Message::RemoveHorizonMod(target_id, project_id)),
                    ].align_y(Alignment::Center).spacing(9)
                )
                .padding(10)
                .width(Length::Fill)
                .style(move |_| glass_style(
                    if enabled { PANEL_LIGHT } else { Color::from_rgba(0.09, 0.10, 0.12, 0.62) },
                    if enabled { EDGE } else { DIVIDER },
                ))
            );
        }
    }

    let mut results_list = column![].spacing(9);
    for project in app.horizon_mod_results.iter().take(18) {
        let installed = app.horizon_installed_mods.iter().any(|item| item.id == project.id);
        let compatible = project.versions.iter().any(|version| {
            version.game == "26.3"
                && version.file.name.ends_with(".hmod")
                && version.capabilities.iter().any(|capability| capability == "registries")
        });
        let signature_required = project.key.is_some()
            || project.versions.iter().any(|version| {
                version.game == "26.3" && version.file.signature.is_some()
            });
        let project_id = project.id.clone();
        let action = if installed {
            Message::Info("Этот Horizon-мод уже установлен.")
        } else if !compatible || signature_required {
            Message::Info("Эту версию пока нельзя безопасно установить автоматически.")
        } else {
            Message::InstallHorizonMod(project_id)
        };
        let action_view: Element<'_, Message> = if installed {
            status_chip("УСТАНОВЛЕН", CYAN_DARK, CYAN)
        } else if signature_required {
            status_chip("ПОДПИСЬ НЕ ПОДДЕРЖАНА", PANEL_LIGHT, ORANGE)
        } else if compatible {
            primary_button(
                if app.mods_busy_project.as_deref() == Some(project.id.as_str()) { "Загрузка…" } else { "Установить" },
                action,
            )
        } else {
            status_chip("НЕТ HMOD ДЛЯ 26.3", PANEL_LIGHT, MUTED)
        };
        let authors = if project.authors.is_empty() {
            "Horizon Registry".to_owned()
        } else {
            project.authors.join(", ")
        };
        let summary = if project.summary.is_empty() {
            project.description.clone()
        } else {
            project.summary.clone()
        };
        results_list = results_list.push(
            container(
                row![
                    mod_icon(project.icon_data.clone(), project.name.clone()),
                    column![
                        text(project.name.clone()).size(12).color(TEXT),
                        text(format!("{} · {} загрузок", authors, format_downloads(project.downloads)))
                            .size(8).color(CYAN),
                        text(summary).size(9).color(MUTED),
                        text(format!("Horizon 26.3 · {} версий", project.versions.len())).size(8).color(SUBTLE),
                    ].spacing(5).width(Length::Fill),
                    action_view,
                ].spacing(12).align_y(Alignment::Center)
            )
            .padding(13)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
        );
    }

    let mut content = column![
        section_header("HORIZON · РЕЕСТР МОДОВ", "Собственные content-моды Horizon из официального реестра."),
        container(
            column![
                row![
                    text_input("Поиск Horizon-модов…", &app.search)
                        .on_input(Message::SearchChanged)
                        .on_submit(Message::SearchMods)
                        .padding(10)
                        .size(10)
                        .width(Length::Fill),
                    primary_button("Найти", Message::SearchMods),
                ].spacing(8),
                targets,
                text(format!("Целевая сборка: {current_profile}")).size(9).color(MUTED),
                text("Устанавливаются проверенные content .hmod с SHA-256. Нативные пакеты требуют отдельной сборки и пока не поддерживаются.")
                    .size(8).color(SUBTLE),
            ].spacing(9)
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE)),
    ].spacing(12).width(Length::Fill);

    if target_count == 0 {
        content = content.push(text("Создай сборку Horizon, чтобы устанавливать HMOD-моды.").size(10).color(MUTED));
    } else {
        content = content.push(
            column![
                row![
                    text("УСТАНОВЛЕННЫЕ HORIZON-МОДЫ").size(9).color(CYAN),
                    Space::new().width(Length::Fill),
                    text(format!("{}", app.horizon_installed_mods.len())).size(9).color(MUTED),
                ].align_y(Alignment::Center),
                installed_list,
            ].spacing(8)
        );
        content = content.push(
            row![
                text("РЕЗУЛЬТАТЫ РЕЕСТРА").size(9).color(CYAN),
                Space::new().width(Length::Fill),
                quiet_button("Обновить", Message::SearchMods),
            ].align_y(Alignment::Center)
        );
        if app.mods_busy {
            content = content.push(text("Загружаю реестр Horizon…").size(9).color(MUTED));
        }
        if let Some(error) = &app.mods_error {
            content = content.push(
                container(text(error.clone()).size(9).color(ORANGE))
                    .padding(11).width(Length::Fill)
                    .style(|_| glass_style(PANEL, EDGE))
            );
        }
        if app.horizon_mod_results.is_empty() && !app.mods_busy && app.mods_error.is_none() {
            content = content.push(text("В реестре не нашлось подходящих Horizon-модов.").size(9).color(MUTED));
        }
        content = content.push(results_list);
    }

    if let Some(notice) = &app.notice {
        content = content.push(
            container(text(notice.clone()).size(9).color(TEXT))
                .padding(10).width(Length::Fill)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
        );
    }
    content.into()
}

fn java_catalog_page(app: &App) -> Element<'_, Message> {
    let selected = app.mod_target_instance.as_deref()
        .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id));
    let mut targets = row![text("СБОРКА").size(9).color(MUTED)].spacing(7).align_y(Alignment::Center);
    let mut target_count = 0usize;
    for instance in app.data.instances.iter().filter(|item| {
        item.platform == GamePlatform::Java && !matches!(item.loader, LoaderKind::Vanilla)
    }) {
        target_count += 1;
        let active = app.mod_target_instance.as_deref() == Some(instance.id.0.as_str());
        let label = format!("{} · {} · {}", instance.name, instance.game_version, loader_label(instance.loader));
        targets = targets.push(
            button(text(label).size(9).color(if active { CYAN } else { TEXT }))
                .on_press(Message::ModTargetSelected(instance.id.0.clone()))
                .padding([8, 11])
                .style(move |theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
                    style.text_color = if active { CYAN } else { TEXT };
                    style.border = Border::default().rounded(9).width(1).color(if active { EDGE_BRIGHT } else { EDGE });
                    if matches!(status, button::Status::Hovered) {
                        style.background = Some(PANEL_LIGHT.into());
                    }
                    style
                })
        );
    }

    let current_profile = selected.map(|item| format!(
        "{} · Minecraft {} · {}",
        item.name, item.game_version, loader_label(item.loader)
    )).unwrap_or_else(|| "Сборка не выбрана".to_owned());

    let query = app.installed_mod_filter.trim().to_lowercase();
    let filtered_files: Vec<_> = app.local_mod_files.iter()
        .filter(|item| query.is_empty()
            || item.title.to_lowercase().contains(&query)
            || item.file_name.to_lowercase().contains(&query)
            || item.version.to_lowercase().contains(&query))
        .collect();
    let visible_files: Vec<_> = filtered_files.iter()
        .take(app.installed_mods_visible)
        .copied()
        .collect();
    let mut installed_list = column![
        text_input("Фильтр установленных модов…", &app.installed_mod_filter)
            .on_input(Message::InstalledModsFilterChanged)
            .padding(9).size(9),
    ].spacing(7);
    if filtered_files.is_empty() {
        installed_list = installed_list.push(
            text(if app.local_mod_files.is_empty() { "В этой сборке пока нет JAR-модов." } else { "По этому фильтру моды не найдены." })
                .size(9).color(SUBTLE)
        );
    } else {
        for item in visible_files {
            let file_name = item.file_name.clone();
            let target_id = app.mod_target_instance.clone().unwrap_or_default();
            let enabled = item.enabled;
            let main_color = if enabled { TEXT } else { SUBTLE };
            let secondary_color = if enabled { MUTED } else { SUBTLE };
            installed_list = installed_list.push(
                container(
                    row![
                        mod_icon_handle_state(
                            app.mod_icon_handles.get(&item.file_name).cloned(),
                            item.title.clone(),
                            enabled,
                        ),
                        column![
                            text(item.title.clone()).size(10).color(main_color),
                            text(format!("{} · {} · {}", item.version, file_name, format_file_size(item.size)))
                                .size(8).color(secondary_color),
                            text(format!(
                                "{} · {}",
                                if enabled { "ВКЛЮЧЁН" } else { "ОТКЛЮЧЁН" },
                                if item.managed { "GLOWSTONECL" } else { "ВРУЧНУЮ / МОДПАКОМ" }
                            ))
                                .size(7).color(if enabled { GREEN } else { SUBTLE }),
                        ].spacing(3).width(Length::Fill),
                        toggler(enabled)
                            .size(19.0)
                            .on_toggle({
                                let target_id = target_id.clone();
                                let file_name = file_name.clone();
                                move |next| Message::SetInstalledModEnabled(target_id.clone(), file_name.clone(), next)
                            }),
                        quiet_button("Удалить", Message::RemoveInstalledModFile(target_id, file_name)),
                    ].align_y(Alignment::Center).spacing(8)
                )
                .padding(10)
                .width(Length::Fill)
                .style(move |_| glass_style(
                    if enabled { PANEL_LIGHT } else { Color::from_rgba(0.09, 0.10, 0.12, 0.62) },
                    if enabled { EDGE } else { DIVIDER },
                ))
            );
        }
        if filtered_files.len() > app.installed_mods_visible {
            installed_list = installed_list.push(
                quiet_button("Показать ещё", Message::ShowMoreInstalledMods)
            );
        }
    }

    let mut results_list = column![].spacing(9);
    for project in app.mod_results.iter().take(18) {
        let installed = app.installed_mods.iter().any(|item| item.project_id == project.project_id);
        let project_id = project.project_id.clone();
        let project_name = project.title.clone();
        let installing = app.mods_busy_project.as_deref() == Some(project.project_id.as_str());
        let button_label = if installing { "Загрузка…" } else { "Установить" };
        let action = if installed {
            Message::Info("Этот мод уже установлен в выбранную сборку.")
        } else if installing {
            Message::Info("Этот мод уже загружается.")
        } else {
            Message::InstallMod(project_id)
        };
        let versions = project.versions.iter().take(5).cloned().collect::<Vec<_>>().join(" · ");
        let versions = if versions.is_empty() { "Совместимая версия".to_owned() } else { versions };
        results_list = results_list.push(
            container(
                row![
                    mod_icon(project.icon_data.clone(), project.title.clone()),
                    column![
                        text(project_name).size(12).color(TEXT),
                        text(format!("от {} · {} загрузок", project.author, format_downloads(project.downloads)))
                            .size(8).color(CYAN),
                        text(project.description.clone()).size(9).color(MUTED),
                        text(versions).size(8).color(SUBTLE),
                    ].spacing(5).width(Length::Fill),
                    if installed {
                        status_chip("УСТАНОВЛЕН", CYAN_DARK, CYAN)
                    } else {
                        primary_button(button_label, action)
                    },
                ].spacing(12).align_y(Alignment::Center)
            )
            .padding(13)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
        );
    }

    let mut content = column![
        section_header("MODRINTH · КАТАЛОГ МОДОВ", "Поиск и установка модов Minecraft Java с учётом версии игры и загрузчика."),
        container(
            column![
                row![
                    text_input("Название мода: Sodium, JEI, Create…", &app.search)
                        .on_input(Message::SearchChanged)
                        .on_submit(Message::SearchMods)
                        .padding(10)
                        .size(10)
                        .width(Length::Fill),
                    primary_button("Найти", Message::SearchMods),
                ].spacing(8),
                targets,
                text(format!("Целевая сборка: {current_profile}")).size(9).color(MUTED),
                text(format!("Моды будут установлены только в эту сборку. В каталоге показано {} JAR-файлов из папки mods; обязательные зависимости Modrinth скачиваются автоматически.", app.local_mod_files.len()))
                    .size(8).color(SUBTLE),
            ].spacing(9)
        )
        .padding(14)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE)),
    ].spacing(12).width(Length::Fill);

    if target_count == 0 {
        content = content.push(
            container(
                column![
                    icon("puzzle", PURPLE, 24.0),
                    text("Сначала нужна Java-сборка с загрузчиком модов").size(13).color(TEXT),
                    text("Создай сборку Minecraft Java и выбери Fabric, Forge, NeoForge или Quilt. После этого вернись в каталог.")
                        .size(9).color(MUTED),
                    primary_button("Создать сборку", Message::Navigate(Page::Instances)),
                ].spacing(8)
            )
            .padding(18).width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
        );
    } else {
        content = content.push(
            column![
                row![
                    text("УСТАНОВЛЕННЫЕ МОДЫ").size(9).color(CYAN),
                    Space::new().width(Length::Fill),
                    text(format!("{}", app.installed_mods.len())).size(9).color(MUTED),
                ].align_y(Alignment::Center),
                installed_list,
            ].spacing(8)
        );
        content = content.push(
            row![
                text("РЕЗУЛЬТАТЫ ПОИСКА").size(9).color(CYAN),
                Space::new().width(Length::Fill),
                quiet_button("Обновить", Message::SearchMods),
            ].align_y(Alignment::Center)
        );
        if app.mods_busy {
            content = content.push(text("Обращаюсь к Modrinth…").size(9).color(MUTED));
        }
        if let Some(error) = &app.mods_error {
            content = content.push(
                container(text(error.clone()).size(9).color(ORANGE))
                    .padding(11).width(Length::Fill)
                    .style(|_| glass_style(PANEL, EDGE))
            );
        }
        if app.mod_results.is_empty() && !app.mods_busy && app.mods_error.is_none() {
            content = content.push(text("Ничего не найдено. Попробуй изменить запрос.").size(9).color(MUTED));
        }
        content = content.push(results_list);
    }

    if let Some(notice) = &app.notice {
        content = content.push(
            container(text(notice.clone()).size(9).color(TEXT))
                .padding(10).width(Length::Fill)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
        );
    }
    content.into()
}

fn format_downloads(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{:.1} млн", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1} тыс.", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

fn source_card(
    name: &'static str,
    description: &'static str,
    status: &'static str,
    accent: Color,
) -> Element<'static, Message> {
    container(
        column![
            text(name).size(11).color(accent),
            text(description).size(11).color(TEXT),
            status_chip(status, PANEL_LIGHT, MUTED),
        ]
        .spacing(8),
    )
    .padding(17)
    .width(Length::Fill)
    .style(|_| glass_style(PANEL, EDGE))
    .into()
}

fn modpacks_page(app: &App) -> Element<'_, Message> {
    let mut results = column![].spacing(10).width(Length::Fill);
    for project in &app.modpack_results {
        let project_id = project.project_id.clone();
        let project_name = project.title.clone();
        let installing = app.modpack_installing.as_deref() == Some(project.project_id.as_str());
        results = results.push(
            container(
                row![
                    mod_icon(None, project.title.clone()),
                    column![
                        text(project.title.clone()).size(12).color(TEXT),
                        text(format!("от {} · {} загрузок", project.author, format_downloads(project.downloads)))
                            .size(8).color(CYAN),
                        text(project.description.clone()).size(9).color(MUTED),
                        text(project.latest_version.as_deref().unwrap_or("Доступные версии Modrinth"))
                            .size(8).color(SUBTLE),
                    ].spacing(5).width(Length::Fill),
                    primary_button(
                        if installing { "Установка…" } else { "Установить" },
                        Message::InstallModpack(project_id, project_name),
                    ),
                ].align_y(Alignment::Center).spacing(12)
            )
            .padding(14)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
        );
    }

    let mut content = column![
        section_header("МОДПАКИ", "Каталог Modrinth · каждый модпак устанавливается в отдельную Java-сборку."),
        container(
            column![
                row![
                    text_input("Найти модпак на Modrinth…", &app.modpack_search)
                        .on_input(Message::ModpackSearchChanged)
                        .on_submit(Message::SearchModpacks)
                        .padding(10)
                        .size(10)
                        .width(Length::Fill),
                    primary_button("Найти", Message::SearchModpacks),
                ].spacing(8),
                row![
                    primary_button("Импортировать локальный .mrpack", Message::PickLocalModpack),
                    text("Можно импортировать собственную сборку без публикации на Modrinth.")
                        .size(9).color(MUTED),
                ].spacing(10).align_y(Alignment::Center),
            ].spacing(10)
        )
        .padding(12)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE)),
    ].spacing(12).width(Length::Fill);

    if app.modpacks_busy {
        content = content.push(text("Загружаю каталог или устанавливаю выбранный модпак…").size(9).color(MUTED));
    }
    if app.modpack_results.is_empty() && !app.modpacks_busy {
        content = content.push(
            container(
                column![
                    icon("package", PURPLE, 25.0),
                    text("Каталог пока пуст").size(12).color(TEXT),
                    text("Найди модпак на Modrinth или импортируй локальный .mrpack выше.").size(9).color(MUTED),
                ].spacing(7).align_x(Alignment::Center)
            )
            .padding(18)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
        );
    }
    content = content.push(results);
    if let Some(notice) = &app.notice {
        content = content.push(container(text(notice.clone()).size(9).color(TEXT))
            .padding(10).width(Length::Fill)
            .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT)));
    }
    content.into()
}

fn resourcepacks_page(app: &App) -> Element<'_, Message> {
    let selected = app.resourcepack_target_instance.as_deref()
        .and_then(|id| app.data.instances.iter().find(|item| item.id.0 == id && item.platform == GamePlatform::Java));
    let current_profile = selected.map(|instance| format!(
        "{} · Minecraft {} · {}",
        instance.name, instance.game_version, loader_label(instance.loader)
    )).unwrap_or_else(|| "Сборка Java не выбрана".to_owned());

    let mut targets = row![text("СБОРКА").size(8).color(MUTED)].spacing(7).align_y(Alignment::Center);
    let mut target_count = 0usize;
    for instance in app.data.instances.iter().filter(|item| item.platform == GamePlatform::Java) {
        target_count += 1;
        let active = app.resourcepack_target_instance.as_deref() == Some(instance.id.0.as_str());
        let target_id = instance.id.0.clone();
        let label = format!("{} · {}", instance.name, instance.game_version);
        targets = targets.push(
            button(text(label).size(8).color(if active { CYAN } else { TEXT }))
                .on_press(Message::SelectResourcePackTarget(target_id))
                .padding([7, 10])
                .style(move |theme, status| {
                    let mut style = button::secondary(theme, status);
                    style.background = Some(if active { CYAN_DARK } else { PANEL_LIGHT }.into());
                    style.text_color = if active { CYAN } else { TEXT };
                    style.border = Border::default().rounded(9).width(1).color(if active { EDGE_BRIGHT } else { EDGE });
                    if matches!(status, button::Status::Hovered) {
                        style.background = Some(PANEL.into());
                    }
                    style
                })
        );
    }

    let mut installed_list = column![].spacing(7);
    if app.resourcepack_installed.is_empty() {
        installed_list = installed_list.push(
            text("В папке resourcepacks этой сборки пока нет ZIP-ресурс-паков.")
                .size(9).color(SUBTLE)
        );
    } else {
        for pack in &app.resourcepack_installed {
            let target_id = app.resourcepack_target_instance.clone().unwrap_or_default();
            let file_name = pack.file_name.clone();
            installed_list = installed_list.push(
                container(
                    row![
                        icon("image", CYAN, 18.0),
                        column![
                            text(pack.title.clone()).size(10).color(TEXT),
                            text(format!("{} · {}", pack.file_name, format_file_size(pack.size)))
                                .size(8).color(MUTED),
                        ].spacing(3).width(Length::Fill),
                        quiet_button("Удалить", Message::RemoveResourcePack(target_id, file_name)),
                    ].spacing(9).align_y(Alignment::Center)
                )
                .padding(9)
                .width(Length::Fill)
                .style(|_| glass_style(PANEL_LIGHT, EDGE))
            );
        }
    }

    let mut results = column![].spacing(9);
    for project in &app.resourcepack_results {
        let project_id = project.project_id.clone();
        let project_name = project.title.clone();
        let installed = app.resourcepack_installed.iter()
            .any(|pack| pack.file_name.starts_with(&format!("{}-", project.project_id)));
        let installing = app.resourcepacks_busy_project.as_deref() == Some(project.project_id.as_str());
        let install_action = if installed {
            status_chip("УСТАНОВЛЕН", CYAN_DARK, CYAN)
        } else {
            primary_button(
                if installing { "Загрузка…" } else { "Установить" },
                Message::InstallResourcePack(project_id),
            )
        };
        results = results.push(
            container(
                row![
                    mod_icon(None, project.title.clone()),
                    column![
                        text(project_name).size(12).color(TEXT),
                        text(format!("от {} · {} загрузок", project.author, format_downloads(project.downloads)))
                            .size(8).color(CYAN),
                        text(project.description.clone()).size(9).color(MUTED),
                        text(format!("{} версий · {}", project.versions.len(), project.slug))
                            .size(8).color(SUBTLE),
                    ].spacing(5).width(Length::Fill),
                    install_action,
                ].spacing(12).align_y(Alignment::Center)
            )
            .padding(13)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
        );
    }

    let mut content = column![
        section_header(
            "РЕСУРС-ПАКИ",
            "Каталог Modrinth · выбирай пакеты оформления и устанавливай их отдельно в каждую Java-сборку."
        ),
        container(
            column![
                row![
                    text_input("Найти текстуры, ресурсы и оформление…", &app.resourcepack_search)
                        .on_input(Message::ResourcePackSearchChanged)
                        .on_submit(Message::SearchResourcePacks)
                        .padding(10)
                        .size(10)
                        .width(Length::Fill),
                    primary_button("Найти", Message::SearchResourcePacks),
                ].spacing(8),
                targets,
                text(format!("Целевая сборка: {current_profile}")).size(9).color(MUTED),
                row![
                    quiet_button("Открыть папку resourcepacks", Message::OpenInstanceFolder(
                        app.resourcepack_target_instance.clone().unwrap_or_default(),
                        "resourcepacks".to_owned()
                    )),
                    quiet_button("Обновить список", Message::SearchResourcePacks),
                ].spacing(8),
            ].spacing(9)
        )
        .padding(13)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE)),
    ].spacing(12).width(Length::Fill);

    if target_count == 0 {
        content = content.push(
            container(
                column![
                    icon("image", SUBTLE, 28.0),
                    text("Сначала создай Minecraft Java сборку").size(12).color(TEXT),
                    text("Ресурс-паки хранятся отдельно в каждой Java-сборке.")
                        .size(9).color(MUTED),
                    primary_button("Создать сборку", Message::OpenCreateInstance),
                ]
                .spacing(8)
                .align_x(Alignment::Center)
            )
            .padding(20)
            .width(Length::Fill)
            .style(|_| glass_style(PANEL, EDGE))
        );
    } else {
        content = content.push(preference_panel(
            "УСТАНОВЛЕННЫЕ РЕСУРС-ПАКИ",
            "Пакеты находятся в папке resourcepacks выбранной сборки. Удаление не затрагивает другие профили.",
            installed_list.into(),
        ));
        if app.resourcepacks_busy || app.resourcepacks_busy_project.is_some() {
            content = content.push(text("Загружаю каталог или устанавливаю ресурс-пак…").size(9).color(MUTED));
        }
        if let Some(error) = &app.resourcepacks_error {
            content = content.push(
                container(text(error.clone()).size(9).color(ORANGE))
                    .padding(10)
                    .width(Length::Fill)
                    .style(|_| glass_style(PANEL, EDGE))
            );
        }
        let results_content: Element<'_, Message> = if app.resourcepack_results.is_empty()
            && !app.resourcepacks_busy
            && app.resourcepacks_error.is_none()
        {
            text("Ничего не найдено. Попробуй другое название.")
                .size(9)
                .color(SUBTLE)
                .into()
        } else {
            results.into()
        };
        content = content.push(
            column![
                row![
                    text("КАТАЛОГ MODRINTH").size(9).color(CYAN),
                    Space::new().width(Length::Fill),
                    text(format!("{} результатов", app.resourcepack_results.len())).size(8).color(MUTED),
                ].align_y(Alignment::Center),
                results_content,
            ].spacing(8)
        );
    }

    if let Some(notice) = &app.notice {
        content = content.push(
            container(text(notice.clone()).size(9).color(TEXT))
                .padding(10)
                .width(Length::Fill)
                .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
        );
    }
    content.into()
}

fn launch_debug_window(app: &App) -> Element<'_, Message> {
    let start = app.launch_output.len().saturating_sub(500);
    let output = if app.launch_output.is_empty() {
        "Ожидание событий запуска…".to_owned()
    } else {
        app.launch_output[start..].join("\n")
    };

    let error_banner: Element<'_, Message> = if let Some(error) = &app.launch_error {
        container(
            column![
                text("ОШИБКА ЗАПУСКА").size(8).color(RED),
                text(error.clone()).size(9).color(TEXT),
                quiet_button("Скопировать ошибку", Message::CopyLaunchError),
            ]
            .spacing(7),
        )
        .padding(12)
        .width(Length::Fill)
        .style(|_| glass_style(Color::from_rgba(0.36, 0.10, 0.12, 0.34), EDGE_BRIGHT))
        .into()
    } else {
        Space::new().height(0).into()
    };

    let close_action: Element<'_, Message> = quiet_button(
        if app.launch_busy.is_some() { "Свернуть" } else { "Закрыть" },
        Message::CloseLaunchConsole,
    );

    let panel = container(
        column![
            row![
                icon("loader", CYAN, 24.0),
                column![
                    text("LAUNCHING · GLOWSTONECL").size(13).color(TEXT),
                    text(app.launch_status.clone()).size(9).color(MUTED),
                ]
                .spacing(4),
                Space::new().width(Length::Fill),
                close_action,
            ]
            .align_y(Alignment::Center)
            .spacing(12),
            error_banner,
            container(
                scrollable(text(output).size(8).color(Color::from_rgb8(206, 214, 224)))
                    .height(Length::Fixed(365.0))
                    .width(Length::Fill),
            )
            .padding(12)
            .width(Length::Fill)
            .style(|_| glass_style(Color::from_rgba(0.035, 0.045, 0.06, 0.96), EDGE)),
            row![
                text(format!("{} строк в буфере", app.launch_output.len())).size(8).color(SUBTLE),
                Space::new().width(Length::Fill),
                quiet_button("Скопировать весь лог", Message::CopyLaunchLog),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(920.0))
    .padding(18)
    .style(|_| glass_style(Color::from_rgba(0.105, 0.12, 0.15, 0.98), EDGE_BRIGHT));

    let dim = container(Space::new().width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.72).into()),
            ..Default::default()
        });

    let centered = container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);

    stack![dim, centered]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn downloads_page(app: &App) -> Element<'_, Message> {
    let active_operation = if let Some(id) = app.launch_busy.as_deref() {
        app.data.instances.iter()
            .find(|instance| instance.id.0 == id)
            .map(|instance| format!("Подготавливается запуск: {} · {}", instance.name, instance.game_version))
    } else if app.mods_busy {
        Some(if let Some(project) = app.mods_busy_project.as_deref() {
            format!("Идёт установка мода: {project}")
        } else {
            "Идёт поиск совместимых модов в выбранном каталоге.".to_owned()
        })
    } else {
        None
    };

    let activity: Element<'_, Message> = if let Some(operation) = active_operation {
        container(
            row![
                icon("loader", CYAN, 22.0),
                column![
                    text("Операция выполняется").size(12).color(TEXT),
                    text(operation).size(9).color(MUTED),
                ]
                .spacing(4),
            ]
            .spacing(11)
            .align_y(Alignment::Center),
        )
        .padding(15)
        .width(Length::Fill)
        .style(|_| glass_style(CYAN_DARK, EDGE_BRIGHT))
        .into()
    } else {
        container(
            column![
                icon("check-circle", GREEN, 24.0),
                text("Нет активных операций").size(13).color(TEXT),
                text("Установка игры, библиотек и модов запускается по запросу из соответствующих разделов.")
                    .size(9).color(MUTED),
            ]
            .spacing(8),
        )
        .padding(18)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE))
        .into()
    };

    column![
        section_header("ЗАГРУЗКИ", "Состояние операций установщика и запуска."),
        if app.launch_output.is_empty() {
            Space::new().height(0).into()
        } else {
            quiet_button("Открыть журнал последнего запуска", Message::OpenLaunchConsole)
        },
        activity,
        container(
            column![
                text("О загрузках").size(12).color(TEXT),
                text("Java- и Horizon-установщики скачивают необходимые компоненты по запросу и выполняют проверку файлов. Полная очередь с процентом, скоростью, журналом и отменой загрузок пока не подключена — здесь не отображаются вымышленные задачи или прогресс.")
                    .size(9).color(MUTED),
            ]
            .spacing(7),
        )
        .padding(15)
        .width(Length::Fill)
        .style(|_| glass_style(PANEL, EDGE)),
    ]
    .spacing(14)
    .into()
}

fn section_header(
    title: impl Into<String>,
    subtitle: impl Into<String>,
) -> Element<'static, Message> {
    row![
        column![
            text(title.into()).size(9).color(CYAN),
            text(subtitle.into()).size(11).color(MUTED),
        ]
        .spacing(3),
        Space::new().width(Length::Fill),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn status_chip(
    label: &'static str,
    background: Color,
    foreground: Color,
) -> Element<'static, Message> {
    container(text(label).size(8).color(foreground))
        .padding([6, 9])
        .style(move |_| glass_style(background, EDGE))
        .into()
}

fn button_icon(label: &str) -> Option<&'static str> {
    if label.contains("Создать") || label.contains("Добавить") || label.contains("Показать ещё") {
        Some("plus")
    } else if label.contains("Установить") || label.contains("Обновить") || label.contains("Проверить") {
        Some("refresh-cw")
    } else if label.contains("Удалить") {
        Some("trash")
    } else if label.contains("Сохранить") {
        Some("save")
    } else if label.contains("Отмена") || label.contains("Закрыть") {
        Some("x")
    } else if label.contains("Обзор") || label.contains("папку") || label.contains("Папку") {
        Some("folder")
    } else if label.contains("GitHub") {
        Some("github")
    } else if label.contains("Релизы") {
        Some("download")
    } else if label.contains("Импорт") {
        Some("package")
    } else if label.contains("Настройки") {
        Some("settings")
    } else if label.contains("Моды") {
        Some("puzzle")
    } else if label.contains("Выбрать") || label.contains("Готово") {
        Some("check")
    } else if label.contains("Играть") || label.contains("Запустить") {
        Some("play")
    } else if label.contains("изображение") {
        Some("image")
    } else {
        None
    }
}

fn action_button_content(
    label: &'static str,
    accent: Color,
    size: f32,
) -> Element<'static, Message> {
    if let Some(icon_name) = button_icon(label) {
        row![
            icon(icon_name, accent, 13.0),
            text(label).size(size).color(TEXT),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    } else {
        text(label).size(size).color(TEXT).into()
    }
}

fn primary_button(label: &'static str, message: Message) -> Element<'static, Message> {
    let control: Element<'static, Message> = button(action_button_content(label, CYAN, 10.0))
        .on_press(message)
        .padding([10, 15])
        .style(|theme, status| {
            let mut style = button::secondary(theme, status);
            style.background = Some(
                if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                    Color::from_rgba(0.95, 0.82, 0.58, 0.26)
                } else {
                    Color::from_rgba(0.95, 0.97, 1.0, 0.12)
                }
                .into(),
            );
            style.text_color = TEXT;
            style.border = Border::default().rounded(13).width(1).color(EDGE_BRIGHT);
            style.shadow = Shadow {
                color: Color::from_rgba(0.88, 0.56, 0.24, if matches!(status, button::Status::Hovered) { 0.28 } else { 0.14 }),
                offset: Vector::new(0.0, if matches!(status, button::Status::Hovered) { 1.0 } else { 3.0 }),
                blur_radius: if matches!(status, button::Status::Hovered) { 20.0 } else { 12.0 },
            };
            style
        })
        .into();
    mouse_area(control).on_enter(Message::HoverButton).into()
}

fn tonal_button(label: &'static str, message: Message) -> Element<'static, Message> {
    let control: Element<'static, Message> = button(action_button_content(label, MUTED, 9.0))
        .on_press(message)
        .padding([10, 14])
        .style(|theme, status| {
            let mut style = button::secondary(theme, status);
            style.background = Some(
                if matches!(status, button::Status::Hovered) {
                    Color::from_rgba(0.94, 0.96, 1.0, 0.10)
                } else {
                    Color::from_rgba(0.94, 0.96, 1.0, 0.06)
                }
                .into(),
            );
            style.text_color = TEXT;
            style.border = Border::default().rounded(16).width(1).color(EDGE);
            style
        })
        .into();
    mouse_area(control).on_enter(Message::HoverButton).into()
}

fn quiet_button(label: &'static str, message: Message) -> Element<'static, Message> {
    let control: Element<'static, Message> = button(action_button_content(label, MUTED, 9.0))
        .on_press(message)
        .padding([10, 14])
        .style(|theme, status| {
            let mut style = button::secondary(theme, status);
            style.background = Some(if matches!(status, button::Status::Hovered) {
                Color::from_rgba(0.95, 0.80, 0.56, 0.17).into()
            } else {
                Color::from_rgba(0.94, 0.96, 1.0, 0.08).into()
            });
            style.text_color = TEXT;
            style.border = Border::default().rounded(11).width(1).color(
                if matches!(status, button::Status::Hovered) { EDGE_BRIGHT } else { EDGE }
            );
            style
        })
        .into();
    mouse_area(control).on_enter(Message::HoverButton).into()
}

fn play_hover_sound() {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    static LAST_PLAYED: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();
    let last = LAST_PLAYED.get_or_init(|| Mutex::new(None));
    if let Ok(mut previous) = last.lock() {
        let now = Instant::now();
        if previous.is_some_and(|time| now.duration_since(time) < Duration::from_millis(180)) {
            return;
        }
        *previous = Some(now);
    }

    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("canberra-gtk-play")
            .args(["-i", "button-pressed"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        unsafe extern "system" { fn MessageBeep(kind: u32) -> i32; }
        unsafe { let _ = MessageBeep(0x40); }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("afplay")
            .arg("/System/Library/Sounds/Tink.aiff")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

fn loader_icon(loader: LoaderKind) -> &'static str {
    match loader {
        LoaderKind::Vanilla => "minecraft",
        LoaderKind::Fabric => "fabric",
        LoaderKind::Forge => "forge",
        LoaderKind::NeoForge => "neoforge",
        LoaderKind::Quilt => "quilt",
        LoaderKind::HorizonContent => "horizon",
        LoaderKind::HorizonNative => "horizon",
    }
}

fn loader_label(loader: LoaderKind) -> &'static str {
    match loader {
        LoaderKind::Vanilla => "Vanilla",
        LoaderKind::Forge => "Forge",
        LoaderKind::NeoForge => "NeoForge",
        LoaderKind::Fabric => "Fabric",
        LoaderKind::Quilt => "Quilt",
        LoaderKind::HorizonContent => "Horizon Content",
        LoaderKind::HorizonNative => "Horizon Native",
    }
}

fn icon(
    name: &'static str,
    color: Color,
    size: f32,
) -> Element<'static, Message> {
    let stroke = format!(
        "#{:02X}{:02X}{:02X}",
        (color.r * 255.0) as u8,
        (color.g * 255.0) as u8,
        (color.b * 255.0) as u8,
    );

    let markup = match name {
        "glowstone" => format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
                <defs>
                    <linearGradient id="glow-face" x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0" stop-color="#FFF4AF"/>
                        <stop offset=".52" stop-color="#F6C96C"/>
                        <stop offset="1" stop-color="#D58C3F"/>
                    </linearGradient>
                    <radialGradient id="glow-halo">
                        <stop offset="0" stop-color="#FFE7A0" stop-opacity=".52"/>
                        <stop offset="1" stop-color="#FFE7A0" stop-opacity="0"/>
                    </radialGradient>
                </defs>
                <circle cx="16" cy="16" r="15" fill="url(#glow-halo)"/>
                <path d="m16 2.8 12 6.8v13.1L16 29.5 4 22.7V9.6L16 2.8Z" fill="url(#glow-face)" stroke="#C58B49" stroke-width="1.1"/>
                <path d="m4 9.6 12 6.9 12-6.9M16 16.5v13" fill="none" stroke="#FFF8D4" stroke-width="1.1" opacity=".9"/>
                <path d="m8 7.4 4 2.2-2 3.5-4-2.3 2-3.4Zm12 1 4-2.2 2 3.5-4 2.3-2-3.6Zm-7 8.1 3-1.8 3 1.8-3 2-3-2Zm-2 7.6 3-1.7 2 3.5-3 1.7-2-3.5Zm8 .1 3-1.7 2 3.5-3 1.7-2-3.5Z" fill="#FFF3B5" opacity=".9"/>
                <path d="m10 5.9 1.3-2.3 1.2 2.3 2.4 1.2-2.4 1.3-1.2 2.3-1.3-2.3-2.3-1.3L10 5.9Zm12 11 1-1.8 1 1.8 1.9 1-1.9 1-1 1.8-1-1.8-1.8-1 1.8-1Z" fill="#FFFCE8"/>
            </svg>"##
        ),
        "diamond" => format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
                <defs>
                    <linearGradient id="crystal" x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0" stop-color="#B8FAFF"/>
                        <stop offset="0.48" stop-color="#43D6F2"/>
                        <stop offset="1" stop-color="#2378D8"/>
                    </linearGradient>
                </defs>
                <path d="M12 1.8 21 7v10l-9 5.2L3 17V7l9-5.2Z" fill="url(#crystal)" stroke="{stroke}" stroke-width="1.2"/>
                <path d="m3 7 9 5.2L21 7M12 12.2v10M7.5 4.4 12 12.2l4.5-7.8" fill="none" stroke="#E8FDFF" stroke-width="1.05" stroke-linejoin="round" opacity=".9"/>
            </svg>"##
        ),
        "minecraft" => format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
                <path d="m12 1.8 10 5.6-10 5.7L2 7.4 12 1.8Z" fill="#63B94A" stroke="{stroke}" stroke-width="1.1" stroke-linejoin="round"/>
                <path d="M2 7.4 12 13.1v9L2 16.5V7.4Z" fill="#95602F" stroke="{stroke}" stroke-width="1.1" stroke-linejoin="round"/>
                <path d="m22 7.4-10 5.7v9l10-5.6V7.4Z" fill="#67401F" stroke="{stroke}" stroke-width="1.1" stroke-linejoin="round"/>
                <path d="m2 7.4 3.1 1.8 2.2-1.1 2.3 1.3 2.4-1.2v4.9L2 7.4Z" fill="#8CD65A" opacity=".9"/>
                <path d="m12 13.1 10-5.7M12 13.1v9" fill="none" stroke="#D6F3C0" stroke-width=".7" opacity=".65"/>
            </svg>"##
        ),
        _ => {
            let path = match name {
                "home" => "M3 10.5 12 3l9 7.5V21h-6v-6H9v6H3V10.5Z",
                "instances" => "M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z",
                "puzzle" => "M8 4a2 2 0 1 1 4 0v2h4v4h2a2 2 0 1 1 0 4h-2v4h-4v-2a2 2 0 1 0-4 0v2H4v-4h2a2 2 0 1 0 0-4H4V6h4V4Z",
                "package" => "m12 3 9 5v8l-9 5-9-5V8l9-5Z M3 8l9 5 9-5 M12 13v8 M7.5 5.5l9 5",
                "download" => "M12 3v12m0 0 4-4m-4 4-4-4 M4 18v3h16v-3",
                "user" => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z M4 21a8 8 0 0 1 16 0",
                "shirt" => "m16 4 5 3-2 5-3-1v9H8v-9l-3 1-2-5 5-3c1 2 2 3 4 3s3-1 4-3Z",
                "image" => "M4 4h16v16H4z M4 16l5-5 4 4 3-3 4 4 M9 9h.01",
                "check-circle" => "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z M8 12l3 3 5-6",
                "circle" => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Z",
                "x" => "M18 6 6 18 M6 6l12 12",
                "save" => "M5 3h12l4 4v14H3V3h2 M7 3v6h10V3 M7 21v-7h10v7",
                "folder" => "M3 6h7l2 2h9v11H3z M3 10h18",
                "external-link" => "M14 4h6v6 M20 4l-9 9 M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
                "settings" => "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1-1.8 3.1-.2-.1a1.7 1.7 0 0 0-1.9.2l-.1.1h-3.6l-.1-.2a1.7 1.7 0 0 0-1.6-1 1.7 1.7 0 0 0-1.1.4l-.2.1-3.1-1.8.1-.2a1.7 1.7 0 0 0-.2-1.9l-.1-.1v-3.6l.2-.1a1.7 1.7 0 0 0 .6-2.7l-.1-.2 1.8-3.1.2.1a1.7 1.7 0 0 0 1.9-.2l.1-.1h3.6l.1.2a1.7 1.7 0 0 0 2.7.6l.2-.1 3.1 1.8-.1.2a1.7 1.7 0 0 0 .2 1.9l.1.1V15Z",
                "search" => "M10.5 18a7.5 7.5 0 1 0 0-15 7.5 7.5 0 0 0 0 15Z M16 16l5 5",
                "community" => "M16 21v-2a4 4 0 0 0-4-4H7a4 4 0 0 0-4 4v2 M9.5 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z M20 8v6 M17 11h6",
                "github" => "M9 19c-4 1.2-4-2-5-3 M16 21v-3.1c0-.9-.3-1.6-.8-2 2.7-.3 5.5-1.3 5.5-6a4.7 4.7 0 0 0-1.3-3.2 4.3 4.3 0 0 0-.1-3.2s-1.1-.3-3.6 1.4a12.4 12.4 0 0 0-6.5 0C6.7 2.2 5.6 2.5 5.6 2.5a4.3 4.3 0 0 0-.1 3.2A4.7 4.7 0 0 0 4.2 9c0 4.7 2.8 5.7 5.5 6-.5.4-.8 1.1-.8 2V21",
                "discord" => "M7 7c3-2 7-2 10 0l2 10c-3 2-11 2-14 0L7 7Z M9 12h.01 M15 12h.01 M8 8 6 5 M16 8l2-3",
                "globe" => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Z M2 12h20 M12 2a15 15 0 0 1 0 20 M12 2a15 15 0 0 0 0 20",
                "chevron-down" => "m6 9 6 6 6-6",
                "chevron-right" => "m9 18 6-6-6-6",
                "arrow-right" => "M4 12h16 M13 5l7 7-7 7",
                "play" => "m8 5 12 7-12 7V5Z",
                "plus" => "M12 4v16 M4 12h16",
                "trash" => "M4 7h16 M10 11v6 M14 11v6 M6 7l1 14h10l1-14 M9 7V4h6v3",
                "check" => "m5 12 4 4L19 6",
                "star" => "m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.3-6.2 3.3 1.2-6.8-5-4.9 6.9-1L12 2Z",
                "shield" => "M12 3 20 6v5c0 5-3.5 8.5-8 10-4.5-1.5-8-5-8-10V6l8-3Z M9 12l2 2 4-4",
                "microsoft" => "M3 3h8v8H3z M13 3h8v8h-8z M3 13h8v8H3z M13 13h8v8h-8z",
                "loader" => "M20 12a8 8 0 1 1-2.3-5.7",
                "java" => "M6 3c-2 4 3 5 0 9 M12 2c-2 4 3 6 0 10 M18 3c-2 4 3 5 0 9 M5 15h14l-2 5H7l-2-5Z M3 22h18",
                "refresh-cw" => "M20 7v5h-5 M4 17v-5h5 M5.6 9a7 7 0 0 1 12-2L20 12 M4 12l2.4 5a7 7 0 0 0 12-2",
                "fabric" => "M4 5h16v14H4z M8 5v14 M16 5v14 M4 10h16 M4 15h16",
                "neoforge" => "M5 19V5l14 14V5",
                "quilt" => "M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z M7 7l10 10",
                                "forge" => "M12 2c3 4-2 6 1 9 2-2 4-3 4-6 4 5 5 10 1 14-4 4-11 3-13-2-2-4 0-9 4-12 0 4 1 5 3 6 1-3-1-5 0-9Z",
                "horizon" => "M3 18 8 6l4 8 4-8 5 12 M3 18h18",
                "modrinth" => "M12 2 22 12 12 22 2 12 12 2Z M12 6 18 12 12 18 6 12 12 6Z",
                _ => "M4 4h16v16H4z",
            };
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{stroke}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"##
            )
        }
    };

    svg::Svg::new(svg::Handle::from_memory(markup.into_bytes()))
        .width(size)
        .height(size)
        .into()
}

fn glass_style(background: Color, edge: Color) -> container::Style {
    container::Style {
        background: Some(background.into()),
        border: Border::default().rounded(16).width(1).color(edge),
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.08),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
        text_color: Some(TEXT),
        ..Default::default()
    }
}
