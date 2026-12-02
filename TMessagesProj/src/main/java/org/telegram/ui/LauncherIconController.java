package org.telegram.ui;

import android.content.ComponentName;
import android.content.Context;
import android.content.pm.PackageManager;

import org.telegram.messenger.ApplicationLoader;
import org.telegram.messenger.R;

public class LauncherIconController {
    public static void tryFixLauncherIconIfNeeded() {
        for (LauncherIcon icon : LauncherIcon.values()) {
            if (isEnabled(icon)) {
                return;
            }
        }

        setIcon(LauncherIcon.TOKOGRAM);
    }

    public static boolean isEnabled(LauncherIcon icon) {
        Context ctx = ApplicationLoader.applicationContext;
        int i = ctx.getPackageManager().getComponentEnabledSetting(icon.getComponentName(ctx));
        // Пока пользователь ничего не выбирал, включённой считается наша иконка:
        // именно она стоит у <application> в манифесте, и переключатель должен
        // показывать выбранным то, что человек видит на рабочем столе.
        return i == PackageManager.COMPONENT_ENABLED_STATE_ENABLED
                || i == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT && icon == LauncherIcon.TOKOGRAM;
    }

    public static void setIcon(LauncherIcon icon) {
        Context ctx = ApplicationLoader.applicationContext;
        PackageManager pm = ctx.getPackageManager();
        pm.setComponentEnabledSetting(icon.getComponentName(ctx), PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                PackageManager.DONT_KILL_APP);
        for (LauncherIcon previous : LauncherIcon.values()) {
            if (previous != icon && isEnabled(previous)) {
                pm.setComponentEnabledSetting(previous.getComponentName(ctx), PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                        PackageManager.DONT_KILL_APP);
            }
        }
    }

    public enum LauncherIcon {
        TOKOGRAM("TokogramIcon", R.color.tokogram_icon_bg_tokogram,
                R.drawable.tokogram_icon_fg_tokogram, R.string.AppIconTokogram),
        BLUEPRINT("BlueprintIcon", R.color.tokogram_icon_bg_blueprint,
                R.drawable.tokogram_icon_fg_blueprint, R.string.AppIconBlueprint),
        RED("RedIcon", R.color.tokogram_icon_bg_red,
                R.drawable.tokogram_icon_fg_red, R.string.AppIconRed),
        NYA("NyaIcon", R.color.tokogram_icon_bg_nya,
                R.drawable.tokogram_icon_fg_nya, R.string.AppIconNya),
        AYU("AyuIcon", R.color.tokogram_icon_bg_ayu,
                R.drawable.tokogram_icon_fg_ayu, R.string.AppIconAyu),
        QUACK("QuackIcon", R.color.tokogram_icon_bg_quack,
                R.drawable.tokogram_icon_fg_quack, R.string.AppIconQuack),
        GO("GoIcon", R.color.tokogram_icon_bg_go,
                R.drawable.tokogram_icon_fg_go, R.string.AppIconGo),
        HAND("HandIcon", R.color.tokogram_icon_bg_hand,
                R.drawable.tokogram_icon_fg_hand, R.string.AppIconHand),
        MONO("MonoIcon", R.color.tokogram_icon_bg_mono,
                R.drawable.tokogram_icon_fg_mono, R.string.AppIconMono),
        NOTHING("NothingIcon", R.color.tokogram_icon_bg_nothing,
                R.drawable.tokogram_icon_fg_nothing, R.string.AppIconNothing),
        PLUS("PlusIcon", R.color.tokogram_icon_bg_plus,
                R.drawable.tokogram_icon_fg_plus, R.string.AppIconPlus),
        TELEGRAM("TelegramIcon", R.color.tokogram_icon_bg_telegram,
                R.drawable.tokogram_icon_fg_telegram, R.string.AppIconTelegramOriginal),
        VINTAGE("VintageIcon", R.color.tokogram_icon_bg_vintage,
                R.drawable.tokogram_icon_fg_vintage, R.string.AppIconVintage),
        AQUA("AquaIcon", R.color.tokogram_icon_bg_aqua,
                R.drawable.tokogram_icon_fg_aqua, R.string.AppIconAqua),
        PREMIUM("PremiumIcon", R.color.tokogram_icon_bg_premium,
                R.drawable.tokogram_icon_fg_premium, R.string.AppIconPremium),
        TURBO("TurboIcon", R.color.tokogram_icon_bg_turbo,
                R.drawable.tokogram_icon_fg_turbo, R.string.AppIconTurbo),
        NOX("NoxIcon", R.color.tokogram_icon_bg_nox,
                R.drawable.tokogram_icon_fg_nox, R.string.AppIconNox);

        public final String key;
        public final int background;
        public final int foreground;
        public final int title;
        public final boolean premium;

        private ComponentName componentName;

        public ComponentName getComponentName(Context ctx) {
            if (componentName == null) {
                componentName = new ComponentName(ctx.getPackageName(), "org.telegram.messenger." + key);
            }
            return componentName;
        }

        LauncherIcon(String key, int background, int foreground, int title) {
            this(key, background, foreground, title, false);
        }

        LauncherIcon(String key, int background, int foreground, int title, boolean premium) {
            this.key = key;
            this.background = background;
            this.foreground = foreground;
            this.title = title;
            this.premium = premium;
        }

    }
}
