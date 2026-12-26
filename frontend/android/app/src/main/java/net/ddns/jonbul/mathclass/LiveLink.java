package net.ddns.jonbul.mathclass;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * The only links the app opens (cycle 52): https://mathclass.jaes.app/live/CODE. Any app can send an
 * intent with any text, so whatever does not match exactly is ignored. No Android classes here: unit
 * tests run on plain Java.
 */
final class LiveLink {

    static final String ORIGIN = "https://mathclass.jaes.app";
    private static final String VIEW = "android.intent.action.VIEW";
    /** The room alphabet has no I, L, O, 0 or 1. What follows ? or # is dropped. */
    private static final Pattern LINK = Pattern.compile(
        Pattern.quote(ORIGIN) + "/live/([A-HJKMNP-Za-hjkmnp-z2-9]{6})/?(?:[?#].*)?"
    );

    private LiveLink() {}

    /** "/live/CODE" in capitals, or null when the intent is not a link to a room. */
    static String path(String action, String url) {
        if (!VIEW.equals(action) || url == null) return null;
        Matcher m = LINK.matcher(url);
        return m.matches() ? "/live/" + m.group(1).toUpperCase(java.util.Locale.ROOT) : null;
    }

    /** Asks the open page to go there (src/utils/appLinks.ts); "true" when it does. `path` comes from path(). */
    static String script(String path) {
        return "typeof mathclassOpenLink === 'function' && mathclassOpenLink('" + path + "')";
    }
}
