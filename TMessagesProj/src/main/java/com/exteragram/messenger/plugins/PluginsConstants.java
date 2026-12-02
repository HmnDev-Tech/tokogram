package com.exteragram.messenger.plugins;

/**
 * Шим строковых констант exteraGram. Значения — те же, что в
 * {@code com.exteragram.messenger.plugins.PluginsConstants} 12.9.0, а не наши
 * внутренние: плагин сравнивает их с тем, что приходит из SDK.
 */
public final class PluginsConstants {

    public static final String PYTHON = app.tokogram.plugins.PluginsConstants.PYTHON;
    public static final String SEND_MESSAGE_HOOK = app.tokogram.plugins.PluginsConstants.SEND_MESSAGE_HOOK;
    public static final String STRATEGY = app.tokogram.plugins.PluginsConstants.STRATEGY;
    public static final String PARAMS = app.tokogram.plugins.PluginsConstants.PARAMS;
    public static final String UPDATE = app.tokogram.plugins.PluginsConstants.UPDATE;
    public static final String UPDATES = app.tokogram.plugins.PluginsConstants.UPDATES;
    public static final String REQUEST = app.tokogram.plugins.PluginsConstants.REQUEST;
    public static final String RESPONSE = app.tokogram.plugins.PluginsConstants.RESPONSE;
    public static final String ERROR = app.tokogram.plugins.PluginsConstants.ERROR;
    public static final String PLUGINS = app.tokogram.plugins.PluginsConstants.PLUGINS;
    public static final String PLUGINS_EXT = app.tokogram.plugins.PluginsConstants.PLUGINS_EXT;
    public static final String PLUGINS_SDK = app.tokogram.plugins.PluginsConstants.PLUGINS_SDK;
    public static final String CREATE_SETTINGS = app.tokogram.plugins.PluginsConstants.CREATE_SETTINGS;
    public static final String APP_START = app.tokogram.plugins.PluginsConstants.APP_START;
    public static final String APP_STOP = app.tokogram.plugins.PluginsConstants.APP_STOP;
    public static final String APP_PAUSE = app.tokogram.plugins.PluginsConstants.APP_PAUSE;
    public static final String APP_RESUME = app.tokogram.plugins.PluginsConstants.APP_RESUME;
    public static final String ON_APP_EVENT = app.tokogram.plugins.PluginsConstants.ON_APP_EVENT;
    public static final String ON_PLUGIN_LOAD = app.tokogram.plugins.PluginsConstants.ON_PLUGIN_LOAD;
    public static final String ON_PLUGIN_UNLOAD = app.tokogram.plugins.PluginsConstants.ON_PLUGIN_UNLOAD;

    private PluginsConstants() {
    }

    public static final class Settings {
        public static final String TYPE = app.tokogram.plugins.PluginsConstants.Settings.TYPE;
        public static final String KEY = app.tokogram.plugins.PluginsConstants.Settings.KEY;
        public static final String TEXT = app.tokogram.plugins.PluginsConstants.Settings.TEXT;
        public static final String SUBTEXT = app.tokogram.plugins.PluginsConstants.Settings.SUBTEXT;
        public static final String ICON = app.tokogram.plugins.PluginsConstants.Settings.ICON;
        public static final String ACCENT = app.tokogram.plugins.PluginsConstants.Settings.ACCENT;
        public static final String RED = app.tokogram.plugins.PluginsConstants.Settings.RED;
        public static final String ON_CLICK = app.tokogram.plugins.PluginsConstants.Settings.ON_CLICK;
        public static final String DEFAULT = app.tokogram.plugins.PluginsConstants.Settings.DEFAULT;
        public static final String ITEMS = app.tokogram.plugins.PluginsConstants.Settings.ITEMS;
        public static final String HINT = app.tokogram.plugins.PluginsConstants.Settings.HINT;
        public static final String MULTILINE = app.tokogram.plugins.PluginsConstants.Settings.MULTILINE;
        public static final String MAX_LENGTH = app.tokogram.plugins.PluginsConstants.Settings.MAX_LENGTH;
        public static final String MASK = app.tokogram.plugins.PluginsConstants.Settings.MASK;
        public static final String ON_CHANGE = app.tokogram.plugins.PluginsConstants.Settings.ON_CHANGE;
        public static final String TYPE_SWITCH = app.tokogram.plugins.PluginsConstants.Settings.TYPE_SWITCH;
        public static final String TYPE_INPUT = app.tokogram.plugins.PluginsConstants.Settings.TYPE_INPUT;
        public static final String TYPE_SELECTOR = app.tokogram.plugins.PluginsConstants.Settings.TYPE_SELECTOR;
        public static final String TYPE_HEADER = app.tokogram.plugins.PluginsConstants.Settings.TYPE_HEADER;
        public static final String TYPE_DIVIDER = app.tokogram.plugins.PluginsConstants.Settings.TYPE_DIVIDER;
        public static final String TYPE_TEXT = app.tokogram.plugins.PluginsConstants.Settings.TYPE_TEXT;
        public static final String TYPE_EDIT_TEXT = app.tokogram.plugins.PluginsConstants.Settings.TYPE_EDIT_TEXT;
        public static final String TYPE_CUSTOM = app.tokogram.plugins.PluginsConstants.Settings.TYPE_CUSTOM;
        public static final String VIEW = app.tokogram.plugins.PluginsConstants.Settings.VIEW;
        public static final String ITEM = app.tokogram.plugins.PluginsConstants.Settings.ITEM;
        public static final String FACTORY = app.tokogram.plugins.PluginsConstants.Settings.FACTORY;
        public static final String FACTORY_ARGS = app.tokogram.plugins.PluginsConstants.Settings.FACTORY_ARGS;
        public static final String CREATE_SUB_FRAGMENT = app.tokogram.plugins.PluginsConstants.Settings.CREATE_SUB_FRAGMENT;
        public static final String ON_LONG_CLICK = app.tokogram.plugins.PluginsConstants.Settings.ON_LONG_CLICK;
        public static final String LINK_ALIAS = app.tokogram.plugins.PluginsConstants.Settings.LINK_ALIAS;

        private Settings() {
        }
    }

    public static final class Strategy {
        public static final String MODIFY = app.tokogram.plugins.PluginsConstants.Strategy.MODIFY;
        public static final String CANCEL = app.tokogram.plugins.PluginsConstants.Strategy.CANCEL;
        public static final String DEFAULT = app.tokogram.plugins.PluginsConstants.Strategy.DEFAULT;
        public static final String MODIFY_FINAL = app.tokogram.plugins.PluginsConstants.Strategy.MODIFY_FINAL;

        private Strategy() {
        }
    }

    public static final class Xposed {
        public static final String REPLACE_HOOKED_METHOD = app.tokogram.plugins.PluginsConstants.Xposed.REPLACE_HOOKED_METHOD;
        public static final String BEFORE_HOOKED_METHOD = app.tokogram.plugins.PluginsConstants.Xposed.BEFORE_HOOKED_METHOD;
        public static final String AFTER_HOOKED_METHOD = app.tokogram.plugins.PluginsConstants.Xposed.AFTER_HOOKED_METHOD;
        public static final String HOOK_FILTERS = app.tokogram.plugins.PluginsConstants.Xposed.HOOK_FILTERS;

        private Xposed() {
        }
    }

    public static final class DevServer {
        public static final String MODULE = app.tokogram.plugins.PluginsConstants.DevServer.MODULE;
        public static final String CLASS = app.tokogram.plugins.PluginsConstants.DevServer.CLASS;
        public static final String START_SERVER = app.tokogram.plugins.PluginsConstants.DevServer.START_SERVER;
        public static final String STOP_SERVER = app.tokogram.plugins.PluginsConstants.DevServer.STOP_SERVER;

        private DevServer() {
        }
    }

    public static final class MenuItemTypes {
        public static final String MESSAGE_CONTEXT_MENU = app.tokogram.plugins.PluginsConstants.MenuItemTypes.MESSAGE_CONTEXT_MENU;
        public static final String DRAWER_MENU = app.tokogram.plugins.PluginsConstants.MenuItemTypes.DRAWER_MENU;
        public static final String MAIN_MENU = app.tokogram.plugins.PluginsConstants.MenuItemTypes.MAIN_MENU;
        public static final String CHAT_ACTION_MENU = app.tokogram.plugins.PluginsConstants.MenuItemTypes.CHAT_ACTION_MENU;
        public static final String PROFILE_ACTION_MENU = app.tokogram.plugins.PluginsConstants.MenuItemTypes.PROFILE_ACTION_MENU;

        private MenuItemTypes() {
        }
    }

    public static final class MenuItemProperties {
        public static final String MENU_TYPE = app.tokogram.plugins.PluginsConstants.MenuItemProperties.MENU_TYPE;
        public static final String ITEM_ID = app.tokogram.plugins.PluginsConstants.MenuItemProperties.ITEM_ID;
        public static final String TEXT = app.tokogram.plugins.PluginsConstants.MenuItemProperties.TEXT;
        public static final String SUBTEXT = app.tokogram.plugins.PluginsConstants.MenuItemProperties.SUBTEXT;
        public static final String ICON = app.tokogram.plugins.PluginsConstants.MenuItemProperties.ICON;
        public static final String ON_CLICK = app.tokogram.plugins.PluginsConstants.MenuItemProperties.ON_CLICK;
        public static final String CONDITION = app.tokogram.plugins.PluginsConstants.MenuItemProperties.CONDITION;
        public static final String PRIORITY = app.tokogram.plugins.PluginsConstants.MenuItemProperties.PRIORITY;

        private MenuItemProperties() {
        }
    }

    public static final class HookFilterTypes {
        public static final String RESULT_IS_NULL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.RESULT_IS_NULL;
        public static final String RESULT_IS_TRUE = app.tokogram.plugins.PluginsConstants.HookFilterTypes.RESULT_IS_TRUE;
        public static final String RESULT_IS_FALSE = app.tokogram.plugins.PluginsConstants.HookFilterTypes.RESULT_IS_FALSE;
        public static final String RESULT_NOT_NULL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.RESULT_NOT_NULL;
        public static final String RESULT_IS_INSTANCE_OF = app.tokogram.plugins.PluginsConstants.HookFilterTypes.RESULT_IS_INSTANCE_OF;
        public static final String RESULT_EQUAL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.RESULT_EQUAL;
        public static final String RESULT_NOT_EQUAL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.RESULT_NOT_EQUAL;
        public static final String ARGUMENT_IS_NULL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.ARGUMENT_IS_NULL;
        public static final String ARGUMENT_IS_TRUE = app.tokogram.plugins.PluginsConstants.HookFilterTypes.ARGUMENT_IS_TRUE;
        public static final String ARGUMENT_IS_FALSE = app.tokogram.plugins.PluginsConstants.HookFilterTypes.ARGUMENT_IS_FALSE;
        public static final String ARGUMENT_NOT_NULL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.ARGUMENT_NOT_NULL;
        public static final String ARGUMENT_IS_INSTANCE_OF = app.tokogram.plugins.PluginsConstants.HookFilterTypes.ARGUMENT_IS_INSTANCE_OF;
        public static final String ARGUMENT_EQUAL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.ARGUMENT_EQUAL;
        public static final String ARGUMENT_NOT_EQUAL = app.tokogram.plugins.PluginsConstants.HookFilterTypes.ARGUMENT_NOT_EQUAL;
        public static final String CONDITION = app.tokogram.plugins.PluginsConstants.HookFilterTypes.CONDITION;
        public static final String OR = app.tokogram.plugins.PluginsConstants.HookFilterTypes.OR;

        private HookFilterTypes() {
        }
    }
}
