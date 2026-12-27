package net.ddns.jonbul.mathclass;

import android.content.Intent;
import android.os.Bundle;
import android.webkit.WebView;
import androidx.activity.EdgeToEdge;
import androidx.activity.OnBackPressedCallback;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {

    /** The start page has been asked for: from now on links go through the open page. */
    private boolean started = false;
    /** Android is bringing back a screen it had closed to save memory. */
    private boolean restored = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        restored = savedInstanceState != null;
        super.onCreate(savedInstanceState); // calls onNewIntent with the intent that opened the app
        started = true;
        EdgeToEdge.enable(this);

        // Android back button/gesture: go back in the web app's history; at its start put the app in the
        // background without closing it, so a match being played is still there.
        // (External links already open in the browser: Capacitor only keeps server.url's host in the WebView.)
        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                WebView webView = webView();
                if (webView != null && webView.canGoBack()) {
                    webView.goBack();
                } else {
                    moveTaskToBack(true);
                }
            }
        });
    }

    /** A link to a Live Match room (cycle 52), with the app closed or already open. */
    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        WebView webView = webView();
        if (webView == null || intent == null) return;
        if (started) setIntent(intent);
        String path = LiveLink.path(intent.getAction(), intent.getDataString());
        if (path == null) return;
        String url = LiveLink.ORIGIN + path;

        if (!started) {
            // Opened again from the list of recent apps: that link was for another day.
            boolean old = (intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0 && !restored;
            if (!old) webView.loadUrl(url);
            return;
        }
        // After onResume. The web app asks first if there are questions on screen; without it (the page is
        // still loading, or there was no connection) there is nothing to lose.
        webView.post(() ->
            webView.evaluateJavascript(LiveLink.script(path), (handled) -> {
                if (!"true".equals(handled)) webView.loadUrl(url);
            })
        );
    }

    private WebView webView() {
        return getBridge() != null ? getBridge().getWebView() : null;
    }
}
