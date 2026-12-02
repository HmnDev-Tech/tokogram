package com.exteragram.messenger.pillstack.core;

import java.util.ArrayList;

public final class PillStackConfig {
    private PillStackConfig() {
    }

    public static ArrayList<Integer> getActivePills() {
        app.tokogram.pillstack.PillStackConfig.loadConfig(false);
        return app.tokogram.pillstack.PillStackConfig.getActivePills();
    }

    public static ArrayList<Integer> getHiddenPills() {
        app.tokogram.pillstack.PillStackConfig.loadConfig(false);
        return app.tokogram.pillstack.PillStackConfig.getHiddenPills();
    }

    public static int getLastActivePillId() {
        app.tokogram.pillstack.PillStackConfig.loadConfig(false);
        return app.tokogram.pillstack.PillStackConfig.lastActivePillId.Int();
    }
}
