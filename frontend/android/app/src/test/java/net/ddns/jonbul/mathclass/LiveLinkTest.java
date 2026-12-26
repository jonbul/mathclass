package net.ddns.jonbul.mathclass;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNull;

import org.junit.Test;

public class LiveLinkTest {

    private static final String VIEW = "android.intent.action.VIEW";

    private static String path(String url) {
        return LiveLink.path(VIEW, url);
    }

    @Test
    public void opensARoom() {
        assertEquals("/live/ABC234", path("https://mathclass.jaes.app/live/ABC234"));
        assertEquals("/live/ABC234", path("https://mathclass.jaes.app/live/abc234"));
        assertEquals("/live/ZYX987", path("https://mathclass.jaes.app/live/ZYX987/"));
        assertEquals("/live/ABC234", path("https://mathclass.jaes.app/live/ABC234?from=chat&x='%22#top"));
    }

    @Test
    public void onlyThisSite() {
        for (String url : new String[] {
            "http://mathclass.jaes.app/live/ABC234",
            "https://jaes.app/live/ABC234",
            "https://mathclass.jaes.app.evil.example/live/ABC234",
            "https://evil.example/https://mathclass.jaes.app/live/ABC234",
            "https://mathclass.jaes.app@evil.example/live/ABC234",
            "https://user@mathclass.jaes.app/live/ABC234",
            "https://mathclass.jaes.app:8443/live/ABC234",
            "https://mathclassxjaes.app/live/ABC234",
            "javascript:alert(1)//https://mathclass.jaes.app/live/ABC234",
            "file:///live/ABC234",
            "//mathclass.jaes.app/live/ABC234",
            " https://mathclass.jaes.app/live/ABC234",
        }) assertNull(url, path(url));
    }

    @Test
    public void onlyAWellFormedCode() {
        for (String rest : new String[] {
            "", "/", "/live", "/live/", "/live/ABC23", "/live/ABC2345", "/live/ABC23O", "/live/ABC231", "/live/ABCI34", "/live/abcl34",
            "/live/ABC 34", "/live/%41BC234", "/live/ABC234/ws", "/live/ABC234/../profile", "/live//ABC234", "/live/ABC23'", "/live/ABC234');x('",
            "/live/ABC234\n", "/live/ABC234?a\nb", "/profile", "/api/live/ABC234", "/LIVE/ABC234",
        }) assertNull(rest, path(LiveLink.ORIGIN + rest));
    }

    @Test
    public void onlyViewIntents() {
        String url = "https://mathclass.jaes.app/live/ABC234";
        assertNull(LiveLink.path("android.intent.action.MAIN", url));
        assertNull(LiveLink.path("android.intent.action.SEND", url));
        assertNull(LiveLink.path(null, url));
        assertNull(LiveLink.path(VIEW, null));
    }

    @Test
    public void asksTheOpenPage() {
        assertEquals("typeof mathclassOpenLink === 'function' && mathclassOpenLink('/live/ABC234')", LiveLink.script("/live/ABC234"));
    }
}
