import Cocoa
import Carbon
import CoreGraphics
import CoreText
import SwiftUI

/// 跨 IMKInputController 實例共享的輸入模式與全／半形狀態
public final class XingYuModeState {
    public static let shared = XingYuModeState()

    public static let bundleID = "com.jerryyen.inputmethod.XingYuIME"
    public static let chineseModeID = "com.jerryyen.inputmethod.XingYuIME.bopomofo"

    /// false = 中英混打模式（「中」）；true = 純英文輸入模式（「A」，無緩衝、無選字）
    public var isEnglishMode: Bool = false

    /// false = 半形模式（預設）；true = 全形模式（由 Shift + Space 切換）
    public var isFullwidthMode: Bool = false

    /// 最近一次互動的控制器弱參考（供選單列狀態圖示直接觸發切換或開啟偏好設定）
    public weak var activeController: XingYuInputController?

    private init() {}

    /// 將 ASCII 可印字元轉為全形對應字元（空白 0x20 -> 全形空白 U+3000，0x21..0x7E -> U+FF01..U+FF5E）
    public static func toFullwidth(_ text: String) -> String {
        var result = String()
        result.reserveCapacity(text.count)
        for scalar in text.unicodeScalars {
            let value = scalar.value
            if value == 0x20 {
                result.append("\u{3000}")
            } else if value >= 0x21 && value <= 0x7E, let wide = UnicodeScalar(value + 0xFEE0) {
                result.append(Character(wide))
            } else {
                result.append(Character(scalar))
            }
        }
        return result
    }

    /// 唯讀查詢目前系統作用中的鍵盤輸入來源是否為行魚輸入法
    public static func isCurrentInputSourceXingYu() -> Bool {
        guard let current = TISCopyCurrentKeyboardInputSource()?.takeRetainedValue(),
              let bundlePtr = TISGetInputSourceProperty(current, kTISPropertyBundleID) else {
            return false
        }
        let bundle = Unmanaged<CFString>.fromOpaque(bundlePtr).takeUnretainedValue() as String
        return bundle == Self.bundleID
    }
}

/// 專屬選單列動態「中 / A」狀態圖示控制器（僅在切換至行魚輸入法時顯示，切回其他輸入法自動隱藏）
public final class MenuBarStatusController: NSObject, NSMenuDelegate {
    public static let shared = MenuBarStatusController()

    private var statusItem: NSStatusItem?
    private let dropdownMenu = NSMenu(title: "行魚輸入法狀態")
    private var iconCache: [String: NSImage] = [:]
    private var hideWorkItem: DispatchWorkItem?
    private var isStarted: Bool = false
    private var isXingYuActive: Bool = false

    public var isEnabledInPreferences: Bool {
        UserDefaults.standard.object(forKey: "XingYu_ShowMenuBarStatusIcon") as? Bool ?? true
    }

    private override init() {
        super.init()
        dropdownMenu.delegate = self
    }

    public func start() {
        guard !isStarted else { return }
        isStarted = true

        DistributedNotificationCenter.default().addObserver(
            self,
            selector: #selector(handleInputSourceChanged(_:)),
            name: NSNotification.Name(kTISNotifySelectedKeyboardInputSourceChanged as String),
            object: nil
        )

        DispatchQueue.main.async { [weak self] in
            self?.syncWithSystemInputSource()
        }
    }

    @objc private func handleInputSourceChanged(_ notification: Notification) {
        DispatchQueue.main.async { [weak self] in
            self?.syncWithSystemInputSource()
        }
    }

    public func markActivated() {
        DispatchQueue.main.async { [weak self] in
            guard let self = self else { return }
            self.hideWorkItem?.cancel()
            self.hideWorkItem = nil
            self.isXingYuActive = true
            self.applyVisibilityAndIcon()
        }
    }

    public func markDeactivated() {
        DispatchQueue.main.async { [weak self] in
            guard let self = self else { return }
            self.hideWorkItem?.cancel()
            let work = DispatchWorkItem { [weak self] in
                self?.syncWithSystemInputSource()
            }
            self.hideWorkItem = work
            // 短暫延遲避免跨 App 切換（兩個 App 皆使用行魚輸入法）時閃爍
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.15, execute: work)
        }
    }

    public func syncWithSystemInputSource() {
        hideWorkItem?.cancel()
        hideWorkItem = nil
        isXingYuActive = XingYuModeState.isCurrentInputSourceXingYu()
        applyVisibilityAndIcon()
    }

    public func refreshVisibility() {
        DispatchQueue.main.async { [weak self] in
            self?.applyVisibilityAndIcon()
        }
    }

    public func updateIcon() {
        DispatchQueue.main.async { [weak self] in
            guard let self = self else { return }
            self.applyVisibilityAndIcon()
        }
    }

    private func ensureStatusItem() -> NSStatusItem {
        if let existing = statusItem {
            return existing
        }
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        item.autosaveName = "XingYuIME_ModeStatusItem"
        item.menu = dropdownMenu
        if let button = item.button {
            button.imagePosition = .imageOnly
        }
        statusItem = item
        return item
    }

    private func applyVisibilityAndIcon() {
        let shouldShow = isXingYuActive && isEnabledInPreferences
        if !shouldShow {
            statusItem?.isVisible = false
            return
        }

        let item = ensureStatusItem()
        let isEnglish = XingYuModeState.shared.isEnglishMode
        let isFullwidth = XingYuModeState.shared.isFullwidthMode

        if let button = item.button {
            button.image = badgeImage(isEnglish: isEnglish, isFullwidth: isFullwidth)
            let modeText = isEnglish ? "純英文 (A)" : "中英混打 (中)"
            let widthText = isFullwidth ? "全形" : "半形"
            button.toolTip = "行魚輸入法：\(modeText)・\(widthText)\n單按 Shift 切換中／英，Shift + Space 切換全／半形"
            button.setAccessibilityTitle("行魚輸入法 \(modeText) \(widthText)")
        }
        item.isVisible = true
    }

    // MARK: - 動態繪製 Retina Template 狀態圖示（半形線框「中」/「A」，全形實心膠囊「中全」/「A全」）
    private func badgeImage(isEnglish: Bool, isFullwidth: Bool) -> NSImage {
        let key = "\(isEnglish ? "en" : "zh")_\(isFullwidth ? "full" : "half")"
        if let cached = iconCache[key] {
            return cached
        }

        let ptSize = NSSize(width: isFullwidth ? 28.0 : 18.0, height: 18.0)
        let image = NSImage(size: ptSize)
        for scale in [1, 2] {
            if let cg = renderBadgeCGImage(isEnglish: isEnglish, isFullwidth: isFullwidth, scale: scale) {
                let rep = NSBitmapImageRep(cgImage: cg)
                rep.size = ptSize
                image.addRepresentation(rep)
            }
        }
        image.isTemplate = true
        iconCache[key] = image
        return image
    }

    private func renderBadgeCGImage(isEnglish: Bool, isFullwidth: Bool, scale: Int) -> CGImage? {
        let ptW: CGFloat = isFullwidth ? 28.0 : 18.0
        let ptH: CGFloat = 18.0
        let pxW = Int(ptW) * scale
        let pxH = Int(ptH) * scale
        let s = CGFloat(scale)

        let cs = CGColorSpaceCreateDeviceRGB()
        guard let ctx = CGContext(
            data: nil,
            width: pxW,
            height: pxH,
            bitsPerComponent: 8,
            bytesPerRow: 0,
            space: cs,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else {
            return nil
        }

        ctx.setAllowsAntialiasing(true)
        ctx.setShouldAntialias(true)
        ctx.setAllowsFontSmoothing(false)
        ctx.setShouldSmoothFonts(false)

        let mainText = isEnglish ? "A" : "中"
        let inset: CGFloat = 1.0 * s
        let boxRect = CGRect(x: inset, y: 1.0 * s, width: ptW * s - inset * 2, height: 16.0 * s)
        let cornerR: CGFloat = 3.5 * s
        let boxPath = CGPath(roundedRect: boxRect, cornerWidth: cornerR, cornerHeight: cornerR, transform: nil)

        if isFullwidth {
            // 全形模式：實心圓角膠囊 + 鏤空「中全」／「A全」
            ctx.setFillColor(NSColor.black.cgColor)
            ctx.addPath(boxPath)
            ctx.fillPath()

            ctx.saveGState()
            ctx.setBlendMode(.clear)

            let mainFont: NSFont = isEnglish
                ? NSFont.systemFont(ofSize: 11.5 * s, weight: .bold)
                : (NSFont(name: "PingFangTC-Semibold", size: 11.0 * s) ?? NSFont.boldSystemFont(ofSize: 11.0 * s))
            let mainAttr = NSAttributedString(string: mainText, attributes: [.font: mainFont, .foregroundColor: NSColor.black])
            let mainLine = CTLineCreateWithAttributedString(mainAttr)
            let mainBounds = CTLineGetBoundsWithOptions(mainLine, [.useGlyphPathBounds])
            let mainX = round(8.5 * s - mainBounds.width / 2.0 - mainBounds.origin.x)
            let mainY = round(9.0 * s - mainBounds.height / 2.0 - mainBounds.origin.y)
            ctx.textMatrix = .identity
            ctx.textPosition = CGPoint(x: mainX, y: mainY)
            CTLineDraw(mainLine, ctx)

            let subFont = NSFont(name: "PingFangTC-Semibold", size: 9.2 * s) ?? NSFont.boldSystemFont(ofSize: 9.2 * s)
            let subAttr = NSAttributedString(string: "全", attributes: [.font: subFont, .foregroundColor: NSColor.black])
            let subLine = CTLineCreateWithAttributedString(subAttr)
            let subBounds = CTLineGetBoundsWithOptions(subLine, [.useGlyphPathBounds])
            let subX = round(20.0 * s - subBounds.width / 2.0 - subBounds.origin.x)
            let subY = round(9.0 * s - subBounds.height / 2.0 - subBounds.origin.y)
            ctx.textMatrix = .identity
            ctx.textPosition = CGPoint(x: subX, y: subY)
            CTLineDraw(subLine, ctx)

            ctx.restoreGState()
        } else {
            // 預設半形模式：macOS 原生圓角線框 + 粗體「中」／「A」
            let strokeW: CGFloat = 1.25 * s
            let strokeRect = boxRect.insetBy(dx: strokeW / 2.0, dy: strokeW / 2.0)
            let strokePath = CGPath(
                roundedRect: strokeRect,
                cornerWidth: cornerR - strokeW / 2.0,
                cornerHeight: cornerR - strokeW / 2.0,
                transform: nil
            )
            ctx.setStrokeColor(NSColor.black.cgColor)
            ctx.setLineWidth(strokeW)
            ctx.addPath(strokePath)
            ctx.strokePath()

            let font: NSFont = isEnglish
                ? NSFont.systemFont(ofSize: 11.5 * s, weight: .bold)
                : (NSFont(name: "PingFangTC-Semibold", size: 11.0 * s) ?? NSFont.boldSystemFont(ofSize: 11.0 * s))
            let attrStr = NSAttributedString(string: mainText, attributes: [.font: font, .foregroundColor: NSColor.black])
            let line = CTLineCreateWithAttributedString(attrStr)
            let bounds = CTLineGetBoundsWithOptions(line, [.useGlyphPathBounds])
            let drawX = round(CGFloat(pxW) / 2.0 - bounds.width / 2.0 - bounds.origin.x)
            let drawY = round(CGFloat(pxH) / 2.0 - bounds.height / 2.0 - bounds.origin.y)
            ctx.textMatrix = .identity
            ctx.textPosition = CGPoint(x: drawX, y: drawY)
            CTLineDraw(line, ctx)
        }

        return ctx.makeImage()
    }

    // MARK: - NSMenuDelegate：點擊狀態圖示時即時更新勾選狀態
    public func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()

        let zhItem = NSMenuItem(
            title: "中英混打模式 (中) — Shift",
            action: #selector(selectChineseMode),
            keyEquivalent: ""
        )
        zhItem.target = self
        zhItem.state = XingYuModeState.shared.isEnglishMode ? .off : .on
        menu.addItem(zhItem)

        let enItem = NSMenuItem(
            title: "純英文輸入模式 (A) — Shift",
            action: #selector(selectEnglishMode),
            keyEquivalent: ""
        )
        enItem.target = self
        enItem.state = XingYuModeState.shared.isEnglishMode ? .on : .off
        menu.addItem(enItem)

        menu.addItem(NSMenuItem.separator())

        let halfItem = NSMenuItem(
            title: "半形模式 — Shift + Space",
            action: #selector(selectHalfwidthMode),
            keyEquivalent: ""
        )
        halfItem.target = self
        halfItem.state = XingYuModeState.shared.isFullwidthMode ? .off : .on
        menu.addItem(halfItem)

        let fullItem = NSMenuItem(
            title: "全形模式 — Shift + Space",
            action: #selector(selectFullwidthMode),
            keyEquivalent: ""
        )
        fullItem.target = self
        fullItem.state = XingYuModeState.shared.isFullwidthMode ? .on : .off
        menu.addItem(fullItem)

        menu.addItem(NSMenuItem.separator())

        let prefsItem = NSMenuItem(title: "偏好設定...", action: #selector(openPreferences), keyEquivalent: ",")
        prefsItem.target = self
        menu.addItem(prefsItem)

        let aboutItem = NSMenuItem(title: "關於行魚輸入法", action: #selector(openAbout), keyEquivalent: "")
        aboutItem.target = self
        menu.addItem(aboutItem)
    }

    @objc private func selectChineseMode() {
        if let controller = XingYuModeState.shared.activeController {
            controller.switchToChineseMode(nil)
        } else {
            XingYuModeState.shared.isEnglishMode = false
            updateIcon()
        }
    }

    @objc private func selectEnglishMode() {
        if let controller = XingYuModeState.shared.activeController {
            controller.switchToEnglishMode(nil)
        } else {
            XingYuModeState.shared.isEnglishMode = true
            updateIcon()
        }
    }

    @objc private func selectHalfwidthMode() {
        if let controller = XingYuModeState.shared.activeController {
            controller.switchToHalfwidthMode(nil)
        } else {
            XingYuModeState.shared.isFullwidthMode = false
            updateIcon()
        }
    }

    @objc private func selectFullwidthMode() {
        if let controller = XingYuModeState.shared.activeController {
            controller.switchToFullwidthMode(nil)
        } else {
            XingYuModeState.shared.isFullwidthMode = true
            updateIcon()
        }
    }

    @objc private func openPreferences() {
        if let controller = XingYuModeState.shared.activeController {
            controller.openPreferences()
        } else {
            let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
            let dictPath = appSupport.appendingPathComponent("XingYuIME/custom_dict.txt").path
            SettingsWindowController.shared.show(engine: nil, customDictPath: dictPath)
        }
    }

    @objc private func openAbout() {
        if let controller = XingYuModeState.shared.activeController {
            controller.openAbout()
        } else {
            let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
            let dictPath = appSupport.appendingPathComponent("XingYuIME/custom_dict.txt").path
            SettingsWindowController.shared.show(engine: nil, customDictPath: dictPath, tab: .about)
        }
    }
}

private struct ModeToastView: View {
    let label: String
    let detail: String?

    var body: some View {
        HStack(spacing: 5) {
            Text(label)
                .font(.system(size: 13, weight: .semibold))
                .foregroundColor(.primary)
            if let detail = detail {
                Text(detail)
                    .font(.system(size: 11, weight: .medium))
                    .foregroundColor(.secondary)
            }
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 5)
        .background(.ultraThinMaterial)
        .cornerRadius(8)
        .overlay(
            RoundedRectangle(cornerRadius: 8)
                .stroke(Color.primary.opacity(0.10), lineWidth: 0.75)
        )
        .shadow(color: .black.opacity(0.16), radius: 6, x: 0, y: 2)
    }
}

/// 輕量不搶焦點之模式切換提示浮窗（顯示中／A 與全形／半形切換回饋）
public final class ModeToastPanel: NSPanel {
    public static let shared = ModeToastPanel()

    private var hostingView: NSHostingView<ModeToastView>?
    private var hideWorkItem: DispatchWorkItem?

    private init() {
        super.init(
            contentRect: NSRect(x: 0, y: 0, width: 96, height: 30),
            styleMask: [.nonactivatingPanel, .fullSizeContentView],
            backing: .buffered,
            defer: true
        )
        self.isOpaque = false
        self.backgroundColor = .clear
        self.hasShadow = false
        self.level = .popUpMenu
        self.isFloatingPanel = true
        self.ignoresMouseEvents = true
        self.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
    }

    public func show(label: String, detail: String? = nil, near point: NSPoint) {
        hideWorkItem?.cancel()

        let view = ModeToastView(label: label, detail: detail)
        if hostingView == nil {
            hostingView = NSHostingView(rootView: view)
            self.contentView = hostingView
        } else {
            hostingView?.rootView = view
        }

        let size = hostingView?.fittingSize ?? NSSize(width: 84, height: 28)
        var targetX = point.x
        var targetY = point.y - size.height - 8

        if let screen = NSScreen.screens.first(where: { NSMouseInRect(point, $0.frame, false) }) ?? NSScreen.main {
            let visible = screen.visibleFrame
            if targetX + size.width > visible.maxX - 8 {
                targetX = max(visible.minX + 8, visible.maxX - size.width - 8)
            }
            if targetX < visible.minX + 8 {
                targetX = visible.minX + 8
            }
            if targetY < visible.minY + 8 {
                targetY = point.y + 24
            }
        }

        self.setFrame(NSRect(x: targetX, y: targetY, width: size.width, height: size.height), display: true)
        self.alphaValue = 1.0
        self.orderFront(nil)

        let work = DispatchWorkItem { [weak self] in
            self?.orderOut(nil)
        }
        hideWorkItem = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.85, execute: work)
    }
}
