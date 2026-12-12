# CapSwap

## English

Caps Lock switches the keyboard layout of the active window; Shift + Caps Lock
works as a classic Caps Lock (case toggle). Runs in the background: no window,
no tray icon. Windows only.

### Build

```
cargo build --release
```

The result is `target\release\capswap.exe`.

### Usage

```
capswap.exe            # run in the background
capswap.exe install    # start automatically at logon
capswap.exe uninstall  # remove from autostart
```

To stop: `taskkill /F /IM capswap.exe`.

### Alternative autostart (without `install`)

Instead of the registry, you can just put a shortcut (or a copy) of `capswap.exe`
into the Startup folder:
`C:\Users\<user>\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup`.
It will run at logon like any other startup program.

## Русский

Caps Lock переключает раскладку клавиатуры активного окна, Shift + Caps Lock —
обычный Caps Lock (смена регистра). Работает в фоне: без окна и трея. Только Windows.

### Сборка

```
cargo build --release
```

Готовый файл: `target\release\capswap.exe`.

### Использование

```
capswap.exe            # запустить в фоне
capswap.exe install    # запускать автоматически при входе в систему
capswap.exe uninstall  # убрать из автозапуска
```

Остановить: `taskkill /F /IM capswap.exe`.

### Альтернативный автозапуск (без `install`)

Вместо реестра можно просто положить ярлык (или копию) `capswap.exe` в папку
«Автозагрузка»: `C:\Users\<user>\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup`.
Она будет запускаться при входе в систему, как любая программа из автозагрузки.
