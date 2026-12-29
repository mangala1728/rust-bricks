# rust-bricks — 純淨零依賴 Rust 函式積木庫（09 合約規範）

[![Zero Dependencies](https://img.shields.io/badge/dependencies-0-brightgreen.svg)](#)
[![09 Contract Compliant](https://img.shields.io/badge/09--contract-100%25-blue.svg)](#)
[![Pure Bricks](https://img.shields.io/badge/bricks-1,282_pure_functions-purple.svg)](#)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#)

> **「不求快開發，一切以狀態可窮舉、邊界可靜態驗證、出事 3 分鐘內定位為最高原則。」**  
> 專為 Antigravity 高放權 AI 代理工作流、Android 跨端 (Kotlin JNI / NDK) 與邊緣節點打造的純 Rust 高性能函式積木庫。

---

## 一、核心設計哲學（Pillars）

1. **100% 零第三方依賴（Zero 3rd-party Dependencies）**
   - 拒絕 `cargo add` 隨機拉入數十個黑箱傳染性依賴（Transitive Dependencies）。
   - 僅依賴 Rust `core` / `alloc` / `std`，可秒級交叉編譯至 Windows、Linux、macOS、Android (`aarch64-linux-android`) 與 WebAssembly (`wasm32`)。
2. **全面落實 09 號合約邊界規範（Contract Boundary）**
   - 每個原始檔開頭必附 `## Map` 接線圖（Role / Inputs / Outputs / Invariants）。
   - 每個函式必標 `// @outputs: N`（輸出狀態基數上界）與 `// @domain: param [min..max]`。
   - **函式入口剛性實作邊界守衛**：越界立即收斂或回傳安全錯誤。
   - **零全域可變狀態（`R09-2`，Zero `static mut`）**、**禁止遞迴（`R09-7`，No Recursion）**、**有界迴圈（`R09-8`）**。
3. **Python 語意對照與資產複利（Rosetta Stone）**
   - 針對 Python 標準庫或常用演算法（如時間差、二分法、滑動視窗、音訊能量計算），提煉其純粹數學與演算法核心，以 Rust 嚴密語法重現，成為跨專案長期技術複利。
4. **指揮官大局思維：廣度泛化與深度泛化雙軸演化（Dual-Axis Evolution）**
   - **橫向廣度泛化**：開闢新領域橋頭堡（手機、音訊、視覺、車載 CAN、金融卡、3D VR 物理、溫控 PID、Agent Harness）。
   - **縱向深度泛化**：深耕細作打穿工業級護城河（如 CAN DBC 跨字節信號解包、ISO 8583 銀行交易點陣圖）。
   - 詳見戰略文件：[`docs/DUAL-AXIS-EVOLUTION-STRATEGY.md`](docs/DUAL-AXIS-EVOLUTION-STRATEGY.md)。

---

## 二、模組方塊圖（Module Map）

> 全庫現已收錄 **251 個模組、1,282 個零依賴純 Rust 函式**；完整機讀索引請見 [`CATALOG.json`](CATALOG.json) / [`CATALOG.yaml`](CATALOG.yaml)。

### 2026-12 焦點新模組（影音導演・安全防線・治理量具）

| 模組 | 函式數 | 核心職責與代表函式 |
|---|---|---|
| [`video_camera_optics`](src/video_camera_optics.rs) | 4 | 鏡頭光學焦距／光圈／景深／散景分級與快門換算（`compute_camera_optics`, `classify_bokeh_tier`, `classify_lens_role`, `format_shutter_label`） |
| [`video_staging_geom`](src/video_staging_geom.rs) | 3 | 3D 分鏡調度幾何檢查：AABB 射線遮擋、高程衝突、180° 越軸計數（`ray_segment_hits_aabb`, `check_elevation_conflict`, `count_axis_side_flips`） |
| [`video_character_feedback`](src/video_character_feedback.rs) | 5 | 角色聖經（Character Bible）回饋歸類、升格判定與 Few-shot 提示詞注入（`classify_feedback_promotion`, `merge_prompt_with_bible`） |
| [`video_motion_qc`](src/video_motion_qc.rs) | 15 | 真 24fps 動態品質、非剛體運動評分、長停格比、五大停格豁免政策、節奏強弱秒與響度規格檢測（`analyze_frame_motion_series`, `analyze_tempo_frames`, `validate_hold_waiver_policy`） |
| [`video_pipeline_graph`](src/video_pipeline_graph.rs) | 10 | 影音管線載入器偵測、影格數/片名規範、FFprobe fps 解析與前置資源預算評估（`detect_loader_kind`, `action_resource_budget`, `evaluate_action_preflight`） |
| [`path_guard`](src/path_guard.rs) | 4 | Track 3 MSA 嚴格路徑防穿越與 symlink 拒收（`strip_trailing_path_markers`, `has_parent_dir`, `reject_symlink_strict`, `resolve_under_root`） |
| [`token_policy`](src/token_policy.rs) | 5 | Track 3 MSA 隱形字元剝離、豁免區段切割與禁用詞政策掃描（`strip_invisibles_and_combining`, `collapse_alnum_lower`, `scan_text_policy`） |
| [`js_dom_xss_scan`](src/js_dom_xss_scan.rs) | 3 | JS/HTML DOM XSS 危險匯流排靜態掃描核心（`is_js_regex_start`, `strip_js_comments_and_quotes`, `find_dom_xss_sinks`） |
| [`terminal_sanitize`](src/terminal_sanitize.rs) | 7 | 終端控制字元／Bidi 格式字元淨化、Markdown 儲存格跳脫與嚴格 UTF-8 解碼（`strip_invisible_format_chars`, `sanitize_md_cell`, `decode_strict_utf8`） |

### 既有領域模組摘要

| 模組 | 職責 | 典型應用場景 |
|---|---|---|
| [`agent_terminal`](src/agent_terminal.rs) | 終端 ANSI 色彩碼脫色淨化、非遞迴極速 Glob 檔案搜尋、PTY 退格鍵與行編輯模擬 | AI 代理馬具 (Agent Harness)、虛擬終端路由、Shell 日誌純文字清洗 |
| [`ai_tensor_train`](src/ai_tensor_train.rs) | 數值穩定 Softmax (防極端溢位)、LayerNorm/RMSNorm (LLaMA/Mistral 核心)、RoPE 旋轉位置編碼、AdamW 步進、融合交叉熵梯度、GELU 激活 | 零依賴 AI 模型訓練迴圈 (nanoGPT/llm.c/micrograd 架構)、邊緣 LLM 推論引擎、神經網路純 Rust 重現 |
| [`math_time`](src/math_time.rs) | 高精度數值夾止、滑動均線、儒略日曆法轉換、占星大限 (Dasha) 比例運算、XorShift64 | 股市量化、時間序列平滑、極速亂數生成 |
| [`audio_vad`](src/audio_vad.rs) | PCM16 音訊取樣點能量 (RMS) 計算、靜音幀判定、CPS 字幕字速審查 | 語音活動檢測 (VAD)、即時翻譯 App、多模態字幕對齊 |
| [`audio_dsp`](src/audio_dsp.rs) | 聲學功率、dBFS 能量、零交越率、Butterworth 高通濾波、語音預加重、軟削峰防破音 | 麥克風音訊前處理、即時降噪前置濾波、音訊串流 |
| [`audio_beamforming_doa`](src/audio_beamforming_doa.rs) | 空氣聲速溫漂補償、陣列空間混疊極限頻率 (Spatial Nyquist)、麥克風幾何導向延遲解算 (TDOA)、2階 Lagrange 分數時延濾波係數、SRP-PHAT 相位變換正規化核、均勻線陣 (ULA) 空間導向向量相位、MUSIC 空間虛擬譜值、延遲求和 (DAS) 波束成形步進、陣列指向性係數 (DI in dB)、廣義副瓣消除器 (GSC) 一階阻斷矩陣 | 智慧音箱/會議麥克風陣列、聲源定位 (DOA)、語音增強與波束成形 (Beamforming)、消滅空間噪聲干擾 |
| [`audio_mfcc_pitch`](src/audio_mfcc_pitch.rs) | Hz 與 Mel 刻度互轉、三角梅爾濾波器組權重、DCT-II 倒頻譜係數 (MFCC)、自相關基頻 (Pitch / F0) 估算、YIN 演算法平方差分與 CMND 歸一化、DRC 軟拐點動態壓縮、Q15 預加重、頻譜平坦度 (SFM) | 語音辨識聲學特徵提取 (ASR)、說話人識別、音高偵測、動態範圍壓縮增益控制、濁音/噪聲分類 |
| [`audio_spectral_codec`](src/audio_spectral_codec.rs) | ITU-T G.711 A-law / u-law (mu-law) 8位元非線性音訊壓擴編解碼、IMA ADPCM 4位元自適應差分脈衝編碼步進、頻譜相減法降噪增益、維納濾波器增益計算、LPC 語音合成濾波器單步、Bark 臨界頻帶率換算、50% 重疊相加 (OLA) 漢寧窗合成步進 | 語音通訊編解碼 (VoIP/PSTN)、輕量嵌入式音訊壓縮 (IMA-ADPCM)、即時頻譜降噪、語音生成與聲學分析 |
| [`audio_wav`](src/audio_wav.rs) | 零依賴 16-bit PCM WAV 檔頭解析與二進位編碼 | 音訊錄音檔存檔、跨平台 WAV 串流解析 |
| [`ring_buffer`](src/ring_buffer.rs) | 純記憶體無鎖固定容量 PCM16 環形緩衝區、批次讀寫、溢出守衛 | 手機麥克風串流 (Oboe/AudioRecord)、感測器事件佇列、消滅 GC 停頓 |
| [`sensor_motion`](src/sensor_motion.rs) | 陀螺儀/加速度計互補濾波姿態融合、1D 卡爾曼濾波、Haversine GPS 大圓距離與航向角 | 手機小遊戲體感控制、防手震、GPS 經緯度去噪與定位 |
| [`gnss_nmea_geodesy`](src/gnss_nmea_geodesy.rs) | NMEA 0183 語句 XOR 異或校驗和、經緯度度分轉十進制度數、WGS84 經緯高 (LLH) 與地心地固直角坐標 (ECEF) 雙向變換 (Bowring 閉式解)、ECEF 轉站心東-北-天 (ENU) 局域坐標、衛星仰角/方位角解算、幾何精度因子 (PDOP/HDOP/VDOP)、大圓大地線前向方位角、偽距鐘差校正、RTK 載波相位周跳檢測 | 車載/無人機高精度 RTK 定位、GNSS 接收機基頻協議解析、地理測繪坐標轉換、衛星星曆可見性計算 |
| [`geo_spatial_projection`](src/geo_spatial_projection.rs) | WGS84 經緯度高度轉地心地固直角坐標 (ECEF)、本地東北天切平面 (ENU)、Web Mercator (EPSG:3857) 正反投影、Slippy Map 瓦片網格坐標換算、UTM 投影分帶、Vincenty 歸化緯度、恒向線航向角、球面角超面積 | GIS 地理資訊系統、Web 地圖引擎 (Google Maps / OSM / Mapbox)、大地測量坐標投影、無人機與衛星導航大地解算 |
| [`spatial_physics`](src/spatial_physics.rs) | 四元數哈密頓乘法、羅德里格向量旋轉、VR 射線拾取求交、彈簧阻尼系統步進 | 3D VR/AR 頭顯與手把姿態追蹤、虛擬手把拉扯動畫、空間射線選取 |
| [`sensor_hardware`](src/sensor_hardware.rs) | 霍爾磁力翻蓋開合偵測、3軸磁力計傾斜補償指南針、閃光燈 PWM 頻閃與 SOS 時序 | 手機磁力皮套偵測、手機傾斜指南針定向、相機補光/求救信號 |
| [`net_telemetry`](src/net_telemetry.rs) | RTT 網路延遲與抖動平滑、零配置 IPv4/IPv6 CIDR 子網比對、私有網段判定 | Wi-Fi/LTE 串流動態緩衝、局域網設備識別、IP 安全檢核 |
| [`vision_yuv`](src/vision_yuv.rs) | Android Camera2 (NV21 / YUV420sp) 預覽幀灰階快速抽取、2x2 平均降採樣、亮度直方圖 | 手機相機邊緣運算、OCR 前處理、條碼辨識、自動曝光評估 |
| [`packet_checksum`](src/packet_checksum.rs) | 零依賴 CRC32 (IEEE 802.3)、Adler-32 校驗、16-bit PCM/感測器專用校驗 | 檔案總管校驗、感測器封包傳輸、PNG/ZIP 區塊校驗 |
| [`pcb_cad_fem`](src/pcb_cad_fem.rs) | Hammerstad 50Ω 微帶線阻抗求解、OpenEMS FDTD CFL 數值時間步長極限、Gerber 座標微米解析、RF 倒角補償、2D 多邊形面積 | KiCad / FreeCAD / OpenEMS 開源 EDA 工具鏈、PCB 高頻射頻走線設計、電磁仿真網格計算 |
| [`crypto_vault`](src/crypto_vault.rs) | 零依賴 SHA-256 摘要、常數時間比較 (防時序側信道攻擊)、XOR 流式混淆 | 機密分片校驗、快照雜湊校驗、敏感字串安全防護 |
| [`crypto_modern_wire`](src/crypto_modern_wire.rs) | RFC 8439 ChaCha20 四分之一輪與 16-word 狀態初始化、Poly1305 金鑰夾緊、32-bit 與 Curve25519 常數時間條件交換 (CSWAP)、安全 Zeroize 記憶體清除、BLAKE2s G 函數混合置換、GF(2^8) 有限域無分支乘法、Shamir 秘密共享門檻多項式求值、RFC 4226 HOTP/TOTP 動態截斷 | 現代線路加密通訊、雙向認證金鑰交換、防側信道時序攻擊、多方門檻密鑰分片、兩步驟動態驗證 (2FA) |
| [`sys_path`](src/sys_path.rs) | 跨平台相對路徑防穿越校驗、史實層只增不刪 (Append-Only) 差異校驗 | 檔案系統守衛、檔案總管路徑校驗、日誌保鮮關卡 |
| [`touch_control`](src/touch_control.rs) | 觸控螢幕消抖、EMA 滑動速度估算、壓力觸控三階遲滯分級、手勢狀態機 | 手機 App 觸控跟手度提升、小遊戲手勢判讀、虛擬搖桿 |
| [`vision_camera_calibration_pnp`](src/vision_camera_calibration_pnp.rs) | 針孔相機 3D 透視投影、Brown-Conrady 徑向與切向鏡頭畸變多項式、定點反向去畸變步進、對極幾何基本矩陣對極線、Sampson 幾何誤差、本質矩陣 E = [t]x R、Hartley 坐標等向歸一化、重投影均方根誤差 (RMSE)、P3P Grunert 餘弦定理邊長約束 | 相機標定 (Camera Calibration)、視覺 SLAM 與立體雙目測距、PnP 空間位姿求解、鏡頭畸變校正、機器視覺幾何定位 |
| [`vision_feature`](src/vision_feature.rs) | Otsu 自適應雙峰二值化、Sobel 3x3 邊緣梯度、積分圖 O(1) 區域像素求和 | 手機相機邊緣 OCR、條碼快速定位、文件邊界掃描、特徵萃取 |
| [`vision_morphology_fast`](src/vision_morphology_fast.rs) | 3x3 二值形態學膨脹/侵蝕、形態學梯度邊緣提取、FAST-9 圓環特徵角點判定、霍夫直線累積索引換算、投影積分直方圖、IoU 邊界框交併比、NCC 標準化互相關樣板匹配、RGB 轉 HSV 色彩空間與環形色相遮罩 | 邊緣視覺特徵提取、目標定位與 NMS 非極大值抑制、OCR 文本行切割、即時樣板比對、HSV 顏色分割 |
| [`vision_optical_flow_homography`](src/vision_optical_flow_homography.rs) | Harris 局部梯度結構張量步進、Lucas-Kanade 2x2 稀疏光流克萊姆法則求解、3x3 單應矩陣 (Homography) 齊次射影轉換、2D 仿射變換前向映射、次像素雙線性插值採樣、3x3 伴隨矩陣求逆、RANSAC 單應內點判定、SE(2) 平面剛體運動變換、Graham Scan 凸包外積轉向判定、2D 點集最小二乘直線擬合 | 影像特徵追蹤、透視投影畸變校正、全景拼接、相機位姿估計、機器視覺引導定位 |
| [`bezier_curve`](src/bezier_curve.rs) | 三次貝茲曲線座標內插、切線速度向量、曲線曲率幾何計算 | 網頁 Wasm 動態圖表、AI 簡報路徑平滑動畫、粒子幾何軌跡 |
| [`motion_dead_reckon`](src/motion_dead_reckon.rs) | 手機慣性導航零速更新 (ZUPT)、一維航位推算積分、觸覺震動馬達多模式時序生成 | 手機遊戲體感位移、步態/停頓消除漂移、馬達短震/警示反饋 |
| [`motion_render_timeline`](src/motion_render_timeline.rs) | Remotion 影格與時間戳雙向精確整數換算、SMPTE 時間碼格式化、CSS Cubic-Bezier 曲線牛頓法求值、SVG 描邊動畫、FFMPEG 剪輯時間字串 | React Remotion 視訊動態渲染、Headless 瀏覽器/Wasm 動態動畫、FFMPEG 影音剪輯管線 |
| [`fast_math`](src/fast_math.rs) | Safe Quake 快速倒數平方根 (0x5f3759df)、純整數開方 isqrt_u64、線性內插 lerp、Hermite 平滑階躍 smoothstep | 邊緣手遊物理引擎、粒子光照著色、UI 動畫平滑過渡 |
| [`geo_collision`](src/geo_collision.rs) | 軸對齊包圍盒 (AABB) 碰撞重疊、2D 線段空間精確交點、Jordan 射線法點在多邊形內外判定 | 手機虛擬按鍵/點擊命中判定、手遊 2D 碰撞、自定義卡片佈局排版 |
| [`instrument_industrial`](src/instrument_industrial.rs) | SCPI 科學計數法零拷貝解析、六位半電表量程指令構建、CANopen SDO 加速下載/心跳訊框、Modbus ASCII LRC/RTU 訊框構建、雙暫存器轉 Float32、DSLogic 深度換算、LiteVNA 步進頻率 | 工廠自動化 (PLC/CANopen/Modbus)、Keysight 34461A / Siglent SDM3065X 六位半電表、DSLogic 邏輯分析儀、LiteVNA 向量網絡分析儀 |
| [`analyzer_sigrok_protocol`](src/analyzer_sigrok_protocol.rs) | 數位邏輯邊緣檢測 (上升沿/下降沿)、抗噪去抖動濾波 (Glitch Filter)、UART 串列取樣中心點偏移、I2C 匯流排條件判定 (START/STOP/DATA)、SPI 模式 (CPOL/CPHA) 取樣沿決定、Dallas 1-Wire 脈衝寬度解碼、Manchester 雙相碼躍變解碼、行程長度編碼 (RLE) 壓縮、遮罩式樣式比對觸發、CAN 總線時間量子 (Tq) 與取樣點比例 | 數位邏輯分析儀 (DSLogic Plus / Saleae / Sigrok)、協定分析儀解碼 (I2C/SPI/UART/1-Wire)、硬體除錯訊號採樣 |
| [`instrument_lxi_hislip`](src/instrument_lxi_hislip.rs) | RFC 4506 XDR 編解碼與 4 位元組對齊填充、ONC RPC (RFC 5531) 呼叫標頭、VXI-11 Create_Link 與 Device_Read 參數序列化、IVI HiSLIP 16-byte 協議封包頭封裝與幻數校驗、LXI mDNS 服務名稱格式化 | 實驗室儀器網路連線 (LXI)、VXI-11 示波器/電表遠端乙太網控制、高速 HiSLIP 協定通訊 |
| [`iot_wire_protocol`](src/iot_wire_protocol.rs) | MQTT 3.1.1/5.0 變長整數 (Variable Byte Integer) 編解碼、PUBLISH 固定頭標誌打包、RFC 7252 CoAP 4-byte 固定頭封裝與 Option 增量壓縮、LoRaWAN MHDR 解碼與 16-bit 訊框計數器解纏繞、Modbus FC 0x10 封裝、RFC 1055 SLIP 串列封裝與轉義還原 | 物聯網雲端對接 (MQTT/CoAP)、遠距離低功耗廣域網 (LoRaWAN)、工控 PLC 多暫存器寫入 (Modbus)、串列通訊網路封裝 (SLIP) |
| [`instrument_scpi_vna`](src/instrument_scpi_vna.rs) | SCPI 儀器指令解析、六位半電表讀值統計、VNA S11 反射係數與 Smith 圓圖阻抗解算、VSWR/回波損耗、示波器過零頻率 | 實驗室儀器自動化 (Keysight/Siglent)、向量網絡分析儀 (LiteVNA)、示波器/六位半電表邊緣控制 |
| [`iso7816_smartcard`](src/iso7816_smartcard.rs) | Luhn 卡號模 10 校驗、ISO 7816 狀態碼判讀、Format 0 PIN Block 密碼塊構造、EMV BER-TLV 解析、敏感記憶體安全擦除 | 金融刷卡機 POS、ATM 提款機、PC/SC 讀卡機、防側信道洩漏 |
| [`nfc_iso14443_ndef`](src/nfc_iso14443_ndef.rs) | ISO 14443 Type A/B 雙位元組 CRC (CRC-A / CRC-B)、ATQA UID 尺寸解析 (4/7/10 bytes)、SAK 選擇確認解碼、NDEF 記錄頭 (TNF/Flags) 解包、NDEF Text 語言與編碼狀態提取、NDEF URI 前綴代碼展開、Mifare Classic 扇區尾塊索引換算、Mifare 訪問控制位 (C1/C2/C3) 權限解碼、FeliCa 訊框校驗 | 手機 NFC 感應、門禁卡讀卡機、電子標籤 (NTAG/Mifare/FeliCa) 資料寫入、捷運交通卡/支付終端 |
| [`cad_geom_model`](src/cad_geom_model.rs) | KiCAD 焊盤孔環寬度 (Annular Ring)、走線間距 (DRC Clearance) 違規校驗、IPC-2152 走線溫升、FreeCAD 圓角弦長/拉伸柱體體積/3D 包圍盒包含、OpenEMS Mur 吸收邊界係數與奈奎斯特網格步長、Remotion 彈簧阻尼比 | PCB 電路板製造驗證 (KiCAD)、開源機構 CAD (FreeCAD)、電磁仿真 (OpenEMS)、網頁影音動態渲染 (Remotion) |
| [`cnc_gcode_toolpath`](src/cnc_gcode_toolpath.rs) | G01 3D 直線插補座標步進、G02/G03 圓弧圓心與起訖角度解算、順/逆時針有向角跨度、3軸進給率速度分解 (mm/min -> mm/s)、G41/G42 刀具半徑左右補償法向量偏移、切削線速度轉主軸轉速 (RPM)、G83 啄鑽循環深度步進、每齒進給量轉進給率、梯形速度輪廓即時進給規劃 | CNC 數控雕刻機、PCB 電路板隔離銑削 (PCB Milling)、CAM 刀具路徑規劃、3D 列印 G-Code 解釋器 |
| [`codec_binary_wire_schema`](src/codec_binary_wire_schema.rs) | CBOR (RFC 8949) 標頭解包、MessagePack 型別分類、ASN.1 DER 長度編解碼、FlatBuffers 虛擬表 (VTable) 欄位偏移尋址、BSON 元素合法性、Avro 64 位元 ZigZag 解碼、12 位元 ADC 緊湊解包、結構體邊界對齊填充、網路位元組序切換 | 嵌入式序列化線路協定 (FlatBuffers / CBOR / MsgPack)、ASN.1 X.509 憑證解析、Avro 大數據管線、感測器高密度位元壓縮打包 |
| [`codec_container_multimedia`](src/codec_container_multimedia.rs) | MP4 / ISOBMFF Atom Box 標頭解析 (FourCC 與 64-bit LargeSize)、WebM / MKV EBML 可變長度整數 (VINT) 解碼、MPEG-TS 188 位元組封包同步/PID/PUSI/CC 檢驗、MPEG-TS PCR (27MHz) 納秒時間戳轉換、FLV 11 位元組 Tag 標頭解碼、ID3v2 28 位元 Syncsafe 整數雙向編解碼、OggS 頁頭封裝驗證與 CRC-32 累加、音訊取樣數轉毫秒時長 | 多媒體封裝串流解析 (Remotion / FFmpeg / WebM / MP4)、無頭瀏覽器影音管線、邊緣串流媒體轉碼、廣播電視 MPEG-TS 解複用 |
| [`codec_lossless_compression`](src/codec_lossless_compression.rs) | LEB128 / Protocol Buffers 7-bit 變長整數 (Varint) 編解碼、ZigZag 64-bit 有符號數映射與解碼、感測器時序一階差分 (Delta) 編解碼步進、行程編碼 (RLE) 統計步進、LZ77 滑動視窗最長匹配前綴搜尋、非字節對齊位元流 (Bit-Packing) 抽樣、CRC-32C (Castagnoli 0x82F63B78) 步進 | 邊緣數據壓縮 (Protobuf/FlatBuffers)、IoT 感測器頻寬節省、時序差分壓縮、儲存與網路校驗 |
| [`fieldbus_building_automation`](src/fieldbus_building_automation.rs) | BACnet MS/TP 標頭 CRC-8 / 資料 CRC-16、歐洲 M-Bus (EN 13757-2) 訊框累加校驗和、M-Bus DIF 資料長度解碼、DLMS/COSEM HDLC 16 位元 FCS、DLMS OBIS 代碼規則檢驗、IEEE 1815 DNP3 16 位元 CRC、HART 儀表縱向 LRC、KNX TP1 訊框同位檢查和、智慧電表脈衝常數轉 kWh | 智慧電表/水表/氣表物聯網、樓宇自動化系統 (BACnet/KNX)、電力自動化監控 (DNP3/DLMS)、工控 HART 智慧傳送器 |
| [`fieldbus_industrial_eth`](src/fieldbus_industrial_eth.rs) | EtherCAT 乙太網訊框頭 (Type 1)/10-byte 數據報頭/WKC 工作計數器驗證/CoE 頭、PROFINET RT 訊框 ID 範圍分類/週期計數器步進、POWERLINK SoC 同步封包/PReq 拆解、Modbus TCP 7-byte MBAP 封包頭封裝與長度校驗 | 工業自動化現場總線、EtherCAT 馬達伺服驅動、PROFINET 工控 PLC 通訊、Modbus TCP 乙太網閘道器 |
| [`fieldbus_motion_cia402`](src/fieldbus_motion_cia402.rs) | CANopen / EtherCAT CoE CiA 402 (IEC 61800-7) 驅動器狀態機躍遷、Controlword/Statusword 編解碼、輪廓位置 (PP) / 速度 (PV) / 原點回歸 (Homing) 參數轉換、跟隨誤差 (Following Error) 越界檢驗、快速停機減速時間 | 工業伺服驅動器 (台達/安川/松下/倍福)、CANopen/EtherCAT 馬達運動控制、多軸協調同步驅動 |
| [`can_bus_frame`](src/can_bus_frame.rs) | CAN 2.0/FD ID 拆解、CAN-FD DLC 長度映射 (0..64)、Modbus RTU CRC16、ISO-TP 單幀封裝、MCU 定時器預分頻重載計算 | 車載 CAN 總線通訊、工控 RS485 模組、STM32/NXP/TI/Microchip 韌體 |
| [`can_lin_bus`](src/can_lin_bus.rs) | 車載 LIN 2.x PID 同位計算、Classic/Enhanced 增強校驗和、I2S 32-bit 數位音訊立體聲解包 | 車身車門/後視鏡/車窗 LIN 控制器、I2S 數位麥克風與音訊編解碼晶片 |
| [`comm_controller`](src/comm_controller.rs) | I2C 7-bit 讀寫訊框、SPI Mode 0..3 映射、5 線 SPI D/C 螢幕命令訊框、QSPI 0xEB 快速讀取、UART 波特率定點除數、DMA 跨架構記憶體對齊 | OLED/TFT 螢幕驅動、QSPI Flash 晶片、串口通信、8/16/32/64-bit CPU DMA 對齊 |
| [`comm_phy_bus`](src/comm_phy_bus.rs) | MIPI CSI-2 短封包 (含 6-bit ECC)、長封包 CRC16、MIPI D-PHY LP 低功耗狀態解碼、DSPI 雙通道讀取、QPI 四線啟用、RGMII 延遲抽頭 (Skew Taps) 與速率控制字、SGMII 1.25Gbps 自協商廣告字、跨架構 8/32-bit FIFO 打包解包 | 相機影像感測器 (CSI-2)、千兆以太網 PHY 介面 (RGMII/SGMII)、雙/四線 SPI Flash、跨 CPU 字長記憶體對齊 |
| [`control_systems_estimation`](src/control_systems_estimation.rs) | Rauch-Tung-Striebel (RTS) 反向卡爾曼平滑增益與狀態回溯、LQR 最佳回授增益與 Riccati 代數方程單步迭代、2D 狀態空間 (State-Space) 離散時間轉移、遞迴最小平方法 (RLS) 遺忘因子參數辨識、Tustin (雙線性) 連續一階濾波器離散化、PID 抗積分飽和 (Back-Calculation)、超前補償器最大相位超前角、滑動模態 (SMC) 邊界層連續飽和無抖振控制、Ljung-Box 殘差一階自相關白雜訊 Q 檢定 | 工業程序控制、無人機與機器人軌跡最佳平滑 (RTS Smoother)、自適應控制與在線系統辨識 (RLS/LQR)、馬達伺服高精度數位濾波 |
| [`clock_pll_rtc`](src/clock_pll_rtc.rs) | 晶振 PLL 鎖相迴路 (M, N, P) 最優倍頻分頻求解、RTC 32.768kHz 晶振拋物線溫漂補償、NTP 雙向網路時鐘對齊與延遲計算 | MCU 系統時鐘樹初始化、高精度 RTC 溫漂校準、物聯網網際網路系統時鐘同步 |
| [`physics_gjk_epa_contact`](src/physics_gjk_epa_contact.rs) | 球體/長方體 GJK (Gilbert-Johnson-Keerthi) 支撐映射、閔可夫斯基差集支撐點、2點/3點單純形原點法向搜尋步進、EPA (Expanding Polytope Algorithm) 三角形外法向量與穿透距離、剛體接觸點相對表面速度、法向碰撞恢復衝量 (含 Baumgarte 穿透穩定化)、庫侖摩擦錐夾止、剛體角衝量增量 | 遊戲與機器人物理引擎、3D 凸多面體精確碰撞偵測 (GJK/EPA)、剛體接觸約束衝量求解 (Impulse Solver)、庫侖摩擦模擬 |
| [`physics_raycast_3d`](src/physics_raycast_3d.rs) | Möller–Trumbore 3D 射線-三角形高速相交、向量鏡面反射、點面有號距離 | 3D VR/AR 頭顯空間選取、雷射筆射線拾取、遊戲光照彈射物理模擬 |
| [`radar_aoa_mti`](src/radar_aoa_mti.rs) | MTI 雙脈衝/三脈衝延遲消除器、雙天線相位單脈衝測角 (AoA)、和差單脈衝比斜率、雷達盲速解算、Range-Doppler 網格轉實體座標、CSR 雜波訊噪比、FMCW 最大無模糊距離/速度、都卜勒頻心估算 | 雷達動目標顯示 (MTI)、毫米波雷達目標空間角度估計、地物雜波抑制、都卜勒頻譜中心校準 |
| [`radar_biomed_dsp`](src/radar_biomed_dsp.rs) | MIMO 正交 Hadamard CDMA 編碼、TDMA 天線排程、FMCW 距離解析度與拍頻測距、微都卜勒胸腔相位解纏繞、生醫呼吸帶通濾波、Q7/Q31 多位元量化 | 毫米波雷達生命徵象 (心跳/呼吸) 監測、FMCW 測距、MIMO 虛擬孔徑相控陣列、跨位元定點數 DSP |
| [`radar_cfar_doppler`](src/radar_cfar_doppler.rs) | 1D CA-CFAR 恒虛警率目標檢測、都卜勒速度解算、微都卜勒呼吸胸腔微動位移、點雲距離分群、MIMO 虛擬孔徑合成 | 毫米波雷達 (77GHz/60GHz)、智慧醫療呼吸心跳非接觸監測、ADAS 自駕車避障、點雲聚類 |
| [`radar_mimo_tracking`](src/radar_mimo_tracking.rs) | MIMO 虛擬天線陣列等效孔徑索引換算、TDMA 發射通道輪詢排程器、CDMA/PMCW 雷達 Barker 雙相編碼 (7/11/13)、脈衝壓縮匹配濾波步進、Capon/MVDR 自適應波束成形權重、GNN 歐氏距與馬氏距波門檢定、1D 卡爾曼濾波量測創新更新、航跡存活確認與信心衰減評分、雙 PRF 多普勒速度解模糊 | 毫米波雷達 MIMO 虛擬孔徑成像、雷達點雲多目標航跡關聯 (GNN/Kalman)、CDMA/PMCW 正交編碼解調、抗模糊測速 |
| [`radar_clustering_dbscan_tracker`](src/radar_clustering_dbscan_tracker.rs) | 毫米波雷達 3D 點雲 DBSCAN 密度可達鄰域判定、核心點簇群 3D 質心與平均都卜勒速度估算、JPDA (聯合機率資料互聯) 關聯權重解算、IMM (交互多模型) 機率轉移步進、CTRV (恆轉彎率與速度) 車輛非線性運動預測、生醫毫米波微弱胸腔呼吸與心跳頻率分離、Swerling 1 RCS 起伏目標檢測 SNR、雷達航跡確認雙門檻 (M/N) 遲滯狀態機 | ADAS 車載毫米波雷達多目標追蹤、自動駕駛車輛 CTRV 運動預測、生醫非接觸生命體徵監測、雷達雜波多目標關聯 (JPDA/IMM) |
| [`fin_apdu_track`](src/fin_apdu_track.rs) | ISO 7816-4 APDU 晶片卡命令封裝與回應解析、磁條 Track 2 卡號效期提取、LRC 校驗 | 金融刷卡機 POS、ATM 讀卡機、晶片卡/磁條卡雙介面支付 |
| [`net_ethernet`](src/net_ethernet.rs) | Ethernet II 訊框解析、802.1Q VLAN Tag 識別、單播/組播/廣播 MAC 位址分類 | 嵌入式網路驅動、以太網閘道器、跨交換機 VLAN 標籤隔離 |
| [`net_tsn_macsec`](src/net_tsn_macsec.rs) | IEEE 802.1AS gPTP 時鐘事件訊息判定、Pdelay 鏈路納秒延遲解算、IEEE 802.1AE MACsec SecTAG 解析與防重放滑動視窗驗證 | 車載時間敏感網路 (TSN / DoIP / SOME/IP)、ADAS 感測器時鐘同步、金融資料中心 Layer 2 硬體加密防禦 |
| [`office_calc_layout`](src/office_calc_layout.rs) | Excel XLOOKUP 查表、PMT 貸款等額本息、NPV 淨現值、PERCENTILE 線性插值、Word Twips/EMUs 換算、貪婪文字折行、PPT 元素等距對齊 | 辦公試算表引擎 (Excel 代碼重現)、Word/PPT 跨平台排版佈局、報表財務精算 |
| [`doc_layout_typography`](src/doc_layout_typography.rs) | 點數 (pt) 與 Twips 雙向換算、TrueType/OpenType UPM 字體單元像素縮放、Word 段落首行縮排/左右邊距、精確行距換算、齊行 (Justified) 空格分攤、Knuth-Plass 排版折行惡化度、表格欄寬等比自動配額、PPT 幻燈片等比自適應居中、斷字連字號懲罰估算 | 專業排版渲染引擎 (Word/PPT 替代)、向量字體度量縮放、雜誌級齊行斷字排版、投影片投映佈局 |
| [`doc_office_drawing_shape`](src/doc_office_drawing_shape.rs) | OpenXML DrawingML EMU 與點數雙向高精度換算、60000分之一度旋轉角轉弧度、向量圖形 2D 仿射矩陣與旋轉 AABB、流程圖正交連接符折點、漸層停止點 sRGB 線性插值、文字框自適應字型縮放、多圖形等距水平均分、投射陰影位移量 | Office 文書圖形排版、DrawingML 向量渲染、流程圖與 SmartArt 幾何路由、PPT 元素精確佈局 |
| [`spc_six_sigma_msa`](src/spc_six_sigma_msa.rs) | 六標準差製程能力 (Cp/Cpk)、常態分佈累積概率 (Phi/erf)、規格內良率與 DPPM、雙邊截斷高斯分佈 (Truncated Normal) 統計值與 PDF、AIAG 車規 MSA 量測系統分析 (Gage R&R EV/AV, %GRR, P/T Ratio, ndc 區分度) | 半導體/電子工廠 SPC 品質管制、車用 IATF 16949 / AIAG MSA 量產放行、精密公差不良率精算 |
| [`spc_msa_advanced`](src/spc_msa_advanced.rs) | 長期性能指標 (Pp/Ppk)、樣本偏度與超額峰度、Box-Cox 冪變換、Shewhart X-bar/R 管制界限、Durbin-Watson 自相關、Weibull 可靠度、Anderson-Darling A² 常態檢定、卡方累積概率近似與 %PV 變異佔比 | 車規半導體良率分析、非高斯長尾製程正態轉換、SPC 管制圖即時監控、產品可靠度壽命預估 |
| [`storage_block_geometry`](src/storage_block_geometry.rs) | MBR CHS 與 32-bit LBA 雙向轉換、MBR 16 位元組分區項解碼、GPT (EFI PART) 標頭簽名與跨度磁區數、RAID 5 異或同位原地累加、RAID 6 GF(2^8) Q-同位乘累加、4K/高級格式對齊偏移、NVMe LBA 格式指數轉磁區位元組、Flash NAND 抹除壽命健康度、二進位容量 (GiB) 解算 | 磁碟分區與檔案系統 (MBR/GPT)、軟體 RAID 陣列 (RAID 5/6)、NVMe/SATA 固態硬碟 4K 對齊檢測、Flash 抹除壽命監控 (SMART) |
| [`quant_finance_market`](src/quant_finance_market.rs) | 技術面 EMA 步進/RSI 強弱/布林通道三軌/MACD、基本面 PE/PB/ROE/FCF Yield、籌碼面 VWAP/大單淨流入率、指數期貨基差 (Contango/Backwardation)/年化持有成本殖利率、匯率調整報酬率 | 量化高頻交易、股市籌碼與基本面精算、期現套利 (Cash & Carry)、跨市場匯率對沖 |
| [`quant_orderbook_l2`](src/quant_orderbook_l2.rs) | L2 最優買賣報價 (BBO) 中間價與基點價差、盤口訂單微觀不平衡度 (OBI)、交易量加權微觀價格 (Stoikov Micro-Price)、多檔深度加權中間價、有效價差、實現價差 (Realized Spread)、Kyle's Lambda 價格衝擊係數、Amihud 非流動性比率、VPIN 毒性訂單流指標步進、TWAP 時間加權平均價 | 高頻做市商造市報價、訂單流毒性預警、大單演算法拆單 (TWAP/VWAP)、市場衝擊成本估算 |
| [`rpa_screen_control`](src/rpa_screen_control.rs) | 螢幕 RGB 感知色彩距離 (Redmean)、模糊色塊找色 (Find Color Patch)、擬人滑鼠移動軌跡、雙擊狀態機、GPIB IEEE 488.1 3線握手、RS485 傳輸時延 | 土法自動化 (按鍵精靈 / PyAutoGUI 替代)、工控儀表 GPIB 握手、RS485 半雙工方向切換 |
| [`rpa_desktop_macro_driver`](src/rpa_desktop_macro_driver.rs) | Win32 / Linux X11 虛擬鍵碼 (Virtual Keycode) 映射、擬人貝茲曲線滑鼠軌跡步進、螢幕像素座標轉 SendInput 65535 絕對空間歸一化、滑鼠點擊標誌封裝、熱鍵修飾符掩碼、OCR 文字模糊容錯編輯距離 (Levenshtein)、螢幕像素色差首匹配點、擬人按鍵延遲抖動 | 桌面 RPA 機器人、按鍵精靈/PyAutoGUI 替代、跨平台桌面自動化操作、防風控擬人輸入 |
| [`rpa_mobile_touch_macro`](src/rpa_mobile_touch_macro.rs) | 螢幕旋轉姿態 (0/90/180/270度) 觸控映射、多指雙指縮放 (Pinch-to-Zoom) 軌跡生成、高斯抖動 (Box-Muller Jitter) 防偵測偏移、UI 節點/OCR 包圍盒中心點、慣性甩動 (Fling Velocity) 指數衰減、Android 虛擬 Keycode 映射、無障礙節點邊界解析、二階貝茲擬人彎曲手勢、長按/拖曳遲滯判定、像素色彩容差比對 | 手機 RPA 自動化測試 (ADB / Auto-Clicker)、手遊自動連點掛機防封鎖、無障礙服務 (AccessibilityService) 觸控模擬、螢幕截圖圖形辨識定位 |
| [`sensor_baro_als`](src/sensor_baro_als.rs) | 巴羅米特氣壓公式國際標準海拔高度解算、OPT3001/BH1750 環境光感測器 Lux 換算 | 智慧手錶/手環爬樓梯氣壓高度計、螢幕自動亮度調節、氣象站 |
| [`sensor_power_meter`](src/sensor_power_meter.rs) | 歐姆定律分流電流計算、庫侖計電量時間積分 (mAh)、單節鋰電池 OCV 開路電壓轉 SOC% | 智慧電池管理系統 (BMS)、可穿戴設備電量百分比顯示、功率計 |
| [`ble_adv_parser`](src/ble_adv_parser.rs) | BLE 4.2/5.0 廣播封包 AD Structure 零拷貝檢索、發射功率、設備名稱、製造商自定義數據解析 | 醫療手環、工廠 Beacon 室內定位、物聯網低功耗廣播解析（消滅 GC 震盪） |
| [`thermal_palette`](src/thermal_palette.rs) | FLIR / MLX90640 攝氏度陣列 5 段式 Ironbow 與 Rainbow 偽彩色映射、矩陣統計 | 無人機電力設備巡檢、紅外線熱斑成像、消滅 Android JNI GC 掉幀 |
| [`dsp_fixed_point`](src/dsp_fixed_point.rs) | Q15 定點數飽和乘法、FIR 濾波器步進卷積、增益調整、浮點互轉 | Cortex-M0/8051 無 FPU 單晶片信號處理、音訊邊緣濾波、整數秒算 |
| [`decision_mcts`](src/decision_mcts.rs) | 蒙地卡羅樹狀搜尋 (MCTS) UCB1 評分、最佳子節點選擇、反向傳播更新、訪問次數溫度策略映射 | 智慧決策系統、棋盤博弈 AI (AlphaGo 核心)、強化學習樹搜索、自主代理多步推理 |
| [`decision_minimax_alphabeta`](src/decision_minimax_alphabeta.rs) | Alpha-Beta 剪枝視窗步進與 Beta 截斷判定、Negamax 負值極大分數轉換、靜態搜尋 (Quiescence Search) 停擺檢驗 (消滅地平線效應)、Zobrist 棋局狀態雜湊 O(1) 增量異或更新、置換表 (Transposition Table) 精確/上下界命中判讀、歷史啟發式著法排序加權、空著裁剪 (Null Move Pruning) 准許判定、MDP 折扣未來回報 (Bellman)、Epsilon-Greedy 探索與利用動作選擇、Q-Learning 貝爾曼最優時序差分更新 | 高效對抗博弈 AI (圍棋/西洋棋/五子棋)、強化學習 Q-Learning 策略收斂、決策樹修剪加速 |
| [`curve_fit_trend`](src/curve_fit_trend.rs) | 物理實驗線性回歸 (斜率/截距/相關係數)、R² 擬合判定係數、Huber 穩健抗噪損失、LOWESS Tricube 局部加權平滑、RBF/Matérn 3/2 核函數、傅立葉特徵映射、SIREN 正弦週期表示、KAN SiLU 活化 | 實驗物理數據擬合、儀表趨勢平滑濾除雜訊、高斯過程回歸核方法、隱式神經表示 (INR)、KAN 神經架構 |
| [`numerical_optimization_gradient`](src/numerical_optimization_gradient.rs) | 一維黃金分割線搜尋步進、Wolfe 充分下降 (Armijo) 與曲率條件檢定、非線性共軛梯度法 (Polak-Ribière CG) 權重步進、BFGS 逆黑塞矩陣秩二更新步進、2D 高斯-牛頓非線性最小二乘步進、Levenberg-Marquardt (LM) 阻尼係數自適應調整、Nelder-Mead 單純形法反射與擴張點運算、餘弦退火學習率預熱排程 (Cosine Warmup) | 機器學習/深度學習訓練優化、非線性參數辨識、物理曲線擬合求解器、機器人反求運動學優化 |
| [`ai_autograd_train`](src/ai_autograd_train.rs) | Micrograd 標量自動求導反向傳播 (加/乘/冪/ReLU)、BPE 詞元頻率統計與合併、GPT-2 因果自注意力遮罩 (Causal Mask)、餘弦退火排程 (Cosine Annealing with Warmup)、全域梯度 L2 Norm 截斷、數值穩定 Log-Sum-Exp | 極簡神經網路訓練迴圈 (Karpathy nanoGPT / llm.c / Raschka)、純 Rust 詞元編碼、微型自求導引擎 |
| [`ai_rl_policy_gradient`](src/ai_rl_policy_gradient.rs) | PPO (Proximal Policy Optimization) 截斷目標函數步進、GAE (Generalized Advantage Estimation) 廣義優勢估計單步遞迴、連續動作高斯策略對數似然、策略香農熵 (Entropy Bonus) 探索度、Gumbel-Max 重參數化抽樣、折扣回報反向累加、Polyak 目標網路軟更新、TD(0) 狀態價值更新步進、價值 Huber 損失 | 強化學習策略最佳化 (RLHF / PPO / DDPG / SAC)、LLM 後訓練對齊 (Reinforcement Learning from Human Feedback)、自主機器人決策控制 |
| [`ai_tensor_gemm`](src/ai_tensor_gemm.rs) | 分塊矩陣乘法 (Tiled GEMM)、Conv2D 卷積前向步進、MaxPool2D 2x2 最大池化、Batch Normalization、Inverted Dropout、Embedding 查找、LeakyReLU、Smooth L1 Loss、餘弦相似度、One-Hot 編碼 | 深度學習神經網路推理與訓練底層算子、邊緣視覺卷積特徵提取、嵌入向量比對 |
| [`ai_transformer_attention`](src/ai_transformer_attention.rs) | 縮放點積注意力 (Scaled Dot-Product Attention) 權重步進、因果自回歸下三角遮罩 (Causal Mask)、SwiGLU 門控前饋神經網路激活、RMSNorm 均方根歸一化與倒數標準差步進、LLM KV-Cache 環形時序切片寫入、Top-P (Nucleus) 核採樣累積截斷、Top-K 候選 Logits 遮罩、溫度係數 Softmax、標籤平滑交叉熵損失 | 大語言模型 (LLM Llama/Mistral/Gemma) 推理核心、自回歸文字生成解碼器、Transformer 注意力機制底層運算 |
| [`dsp_fft_radix2`](src/dsp_fft_radix2.rs) | Cooley-Tukey 基-2 (Radix-2) 快速傅立葉轉換 (FFT/IFFT)、Q15 定點數蝶形運算、位元反轉置換 | 雷達頻譜分析、圖像去噪、音訊壓縮與濾波、無 FPU 單晶片信號處理 |
| [`dsp_fft_multirate_2d`](src/dsp_fft_multirate_2d.rs) | Goertzel 演算法單點目標頻率能量 (DTMF 雙音多頻)、基-4 (Radix-4) 蝶形運算單元、Chirp Z-Transform (CZT) 藍寶石調頻核、2D 頻譜中心化 (-1)^(u+v)、2D 高斯低通與高通濾波核、希爾伯特解析信號瞬時相位與頻率解算 | 雷達都卜勒高解析度頻譜放大 (CZT)、2D 頻域影像去噪與微動特徵提取、調頻 (FM) 解調 |
| [`crypto_kdf`](src/crypto_kdf.rs) | PKCS#7 區塊填充與常數時間去填充（防 Padding Oracle）、PBKDF 加鹽拉伸、KDF 工作密鑰衍生 | 金融 ATM/POS 刷卡機、硬體安全模組 (HSM)、加密通訊韌體 |
| [`crypto_dukpt`](src/crypto_dukpt.rs) | ANSI X9.24 DUKPT 交易金鑰衍生、21-bit 交易計數器管理、PIN/Data 變體金鑰生成 | 金融刷卡機 POS、ATM 提款機每筆交易動態密鑰（防前向破解） |
| [`motor_stepper`](src/motor_stepper.rs) | 步進馬達梯形加減速微秒延遲計算、正交 AB 編碼器 4x 倍頻狀態機、行程換算 | 3D 列印機、CNC 雕刻機、送錫機、工控滑台高精度運動控制 |
| [`robotics_motion_profile`](src/robotics_motion_profile.rs) | 2-Link 平面機械臂逆向/正向運動學 (IK/FK)、雅可比奇異點檢測、梯形與 S-curve 躍度運動曲線、Q15 步進微步電流比、關節軟極限、滾珠螺桿導程 | 工業機械手臂 (SCARA/Delta)、六軸協作機器人逆解、高階 CNC 運動控制器 |
| [`robotics_6dof_slerp`](src/robotics_6dof_slerp.rs) | 6 軸機械手臂腕部球心解耦、單位四元數 SLERP 球面線性插值、Rodrigues 旋轉軸角與 SO(3) 矩陣互轉、五次多項式零衝擊軌跡規劃、單連桿重力負載靜力矩補償、笛卡爾直線插補 (Blend) | 六軸工業手臂 (UR5/Puma 560) 運動學逆解、末端姿態平滑過渡、無衝擊點對點軌跡規劃 |
| [`robotics_dynamics_jacobian`](src/robotics_dynamics_jacobian.rs) | 2 連桿平面雅可比末端線速度、Yoshikawa 可操縱度橢球指標、雅可比轉置力矩換算 (tau = J^T * F)、柯氏力與離心力矩、關節空間對稱慣性矩陣 (M 矩陣)、人工勢場關節極限斥力、前向歐拉動力學狀態積分、計算力矩控制 (Computed Torque)、庫侖與黏性關節摩擦力、笛卡爾順應性阻抗彈簧力 | 工業機器人動力學前饋補償、協作機器人順應性力控/碰撞偵測、柔性裝配阻抗控制、高精度軌跡跟隨 |
| [`robotics_ukf_attitude_estimator`](src/robotics_ukf_attitude_estimator.rs) | Unscented Transform (UKF) Van der Merwe 權重係數解算、1D 協方差 Cholesky 根 Sigma 點擴展、MEKF 四元數小角度誤差乘法步進、四元數機體轉慣性座標向量旋轉、空氣動力學動壓 (q=0.5*rho*v^2)、空速音速馬赫數、X 型四軸推力力矩分配混控、傾斜補償磁羅盤偏航角、Madgwick 重力誤差梯度步進、無刷馬達推力比轉 ESC PWM 微秒 | 無人機飛控 (PX4 / ArduPilot / Betaflight)、姿態航向參考系統 (AHRS)、四軸飛行力學動力分配、慣性導航與非線性卡爾曼濾波 |
| [`env_sensor`](src/env_sensor.rs) | SHT3x 溫濕度 CRC8 校驗、Magnus-Tetens 露點溫度計算、美國/台灣 EPA PM2.5 AQI 換算 | 恆溫恆濕環境試驗箱、防凝露結霜控制、智慧家庭環境儀 |
| [`thermal_pid`](src/thermal_pid.rs) | 抗積分飽和 PID 閉環控制器、10k NTC 阻值轉攝氏度、人眼對數視覺 PWM 映射、電功率計算 | 恆溫烙鐵/烘烤箱韌體、智能溫控濕度箱、LED 呼吸燈、電量監控 |
| [`text_cleaner`](src/text_cleaner.rs) | UTF-8 邊界安全截斷、字詞邊界智能折行、CJK 字元計數 | 字幕視線居中 (RSVP)、翻譯文字流緩衝管理 |
| [`terminal_sanitize`](src/terminal_sanitize.rs) | 終端 CSI/OSC 狀態機剝除、Bidi/Trojan-Source 防護、資料/Markdown 雙層解耦消毒（防雙重跳脫）、JSON `U+2028`/`U+2029` 跳脫、有界讀取嚴格 UTF-8 解碼 | `agy-kit skill-health`、`ratify-report`、`msa` 與所有 CLI/Markdown/JSON 輸出安全防護 |
| [`json_repair`](src/json_repair.rs) | 大模型輸出 JSON 容錯修復（去 Markdown 圍欄、合併前導引號、自動補逗點、內部引號跳脫、尾逗點丟棄、溢出括號清理） | AI 代理結構化輸出解析、即時口譯 App、端側 LLM 輸出清洗 |
| [`decision_systemone`](src/decision_systemone.rs) | System One 輕量決策模型 (Verdict: Allow/Block/Escalate)、微微秒風險評估、發票金額與統編確定性對齊、Modal 帳單快照解析與 $30 免費額度健康守衛 | AI 代理 Hook 防禦攔截、發票自動核銷對齊、雲端 Serverless GPU 帳單配額管理 |
| [`four_corner_triage`](src/four_corner_triage.rs) | 四角／二角挑戰件自動化 3-Way+條件分流判決（Pass/RepairSystem/RecalibrateThreshold/SpecOrSampleInvalid/ConditionalFault）、樣本池互斥檢查、`1.2Δ` 盲測偏移與輪替／合成配額守衛 | 透明箱 v3 量具校準、公差邊界挑戰集管理、防止「測自己過關」與過擬合 |
| [`stat_two_gate`](src/stat_two_gate.rs) | 統計兩關核心引擎：未知分佈罰則（`σ×1.3 + 0.25×tol`）、單尾 Wilson / Clopper-Pearson 下界、`N_min` 數學死鎖線、逃逸不良率 `P(Bad\|Pass)`、三區循序檢驗、墨菲累積曝險 `1-(1-p)^N` 與 Pass@1／不可逆政策閘 | AI 評估統計誠實性把關、高風險不可逆操作機械閘門、避免樣本拆分 `N=1` 粉飾 |
| [`stat_pipeline_policy`](src/stat_pipeline_policy.rs) | 統計兩關管線反錨定與時序不變量積木：100% safe Rust 全深度疊代剝除 `mech_pass` / `mech_verdict` / `policy_verdict`、單一 JSON 物件完整性檢查、機械先於模型時序驗證 (`t_sem_ns > t_mech_ns`) | `agy-kit gov-stat-gate` 原生管線、防止語意裁判受機械 PASS 標籤錨定 |
| [`gate_legacy_policy`](src/gate_legacy_policy.rs) | 舊版篩檢關卡純策略積木：考券歷史洩漏偵測、語意版本號解析與比較、AI/機器人作者退路字詞比對、`DECISIONS` 括號外目標解析與 R13-9 非對稱安全欄位檢核 | `agy-kit gate-exam-leak` / `gate-env` / `gate-human-commit` / `gate-decisions-status` / `gate-safety` 原生關卡 |
| [`gate_text_audit`](src/gate_text_audit.rs) | 規範文字與懸案結構稽核積木：條文／法典去標點正規化、粗體片語抽取、懸案危險指令與史實層單調子序列檢查、以及模型執照雙側 Wilson 95% 信賴區間 | `agy-kit gate-rules-drift` / `gate-case` / `gate-model` 原生關卡 |
| [`ctx_knowledge_core`](src/ctx_knowledge_core.rs) | 知識預算與摘要壓縮純積木：CJK+ASCII token 估算法、有界摘要壓縮、slug 合法性與平閏年 YYYY-MM-DD 日期換算 | `agy-kit ctx` / `ctx-dossier` 記憶預算與經驗索引管理 |
| [`hook_guard_policy`](src/hook_guard_policy.rs) | Hook 防線與 MSA 雙欄分帳純積木：引述與否定詞過濾、命令切分、暫存與跨 OS 相對路徑正規化、量具／產品分帳矩陣 | `agy-kit hook` / `agy-kit msa-run` 熱路徑守衛與 MSA 判決 |
| [`polyglot_lint_core`](src/polyglot_lint_core.rs) | 多語言靜態詞法與安全弱點純積木：C/Kotlin/JS 註解字串剝離、巢狀深度計數、`@hw-fact` 單位換算、CVSS 嚴重度與 CWE 家族分群 | `agy-kit safety-lint` / `kt-lint` / `js-lint` / `sec-summarize` |
| [`code_map_audit`](src/code_map_audit.rs) | 架構地圖與驗收追溯純積木：四層架構偵測、考券雙字元重疊基點、TRACE-MATRIX TSV 驗核與 Mermaid 流程圖生成 | `agy-kit code-map` / `gate-exam` / `gate-acceptance` |
| [`handoff_vault_policy`](src/handoff_vault_policy.rs) | 交接策略與安全擦除純積木：選項夾緊、預算門檻解析、警訊分級、多輪覆寫次數守衛與執照通過率核算 | `agy-kit gh-cli` / `handoff` / `vault-backup` / `license-evidence` |
| [`osint_compliance_fcc`](src/osint_compliance_fcc.rs) | FCC OSINT 認證情報採集與 TSV 生成、5 星供應鏈相依邊衍生、合規評分與識別碼解密 | 工業情報採集、硬體供應鏈相依分析、FCC 設備認證破梗與知識圖譜生成 |

---

## 三、通用領域下水道標準與子函數規格邊界指南（Universal Domain Pipe Standards）

> **【三方同一把尺・刻度不踩雷】**  
> 為杜絕跨語言、跨平台（x86/ARM/Wasm/Android）的浮點誤差、NaN 毒化及時空抖動，**定義者（Architect）、碼工（Coder/Cloud Farmer）、用戶（AI 代理/調用端）**全體依據同一套剛性量尺協同作業。  
> 完整規格請參閱：[`docs/SUBFUNCTION-BOUNDARY-AND-PIPE-STANDARDS.md`](docs/SUBFUNCTION-BOUNDARY-AND-PIPE-STANDARDS.md) 與 [`specs/README.md`](specs/README.md)。

### 1. 通用度量衡與定點數精度刻度表（The Common Precision Scale）

| 領域刻度 | 欄位型別 | 比例因數 (Scale) | 合法定義域 (Domain) | 物理意義與轉換範例 |
|---|---|---|---|---|
| **時間 (Bus 1)** | `ts_us: u64` | $1\text{ us}$ | `0 .. 1.84e19` | Unix Epoch UTC 微秒（高速串流磁軌專用） |
| **時間 (Bus 2/3)** | `ts_sec: u64` | $1\text{ s}$ | `0 .. 4.10e9` | Unix Epoch UTC 秒（歷史雙時態地層，至 2100 年） |
| **時間 (相對論)** | `relativistic_drift_ps: i64` | $1\text{ ps} (10^{-12}\text{ s})$ | $-2^{63} .. 2^{63}-1$ | 愛因斯坦廣義/狹義相對論原時時間膨脹累積偏移 |
| **角度 (黃道/經緯)** | `angle_milli_deg: u32/i32` | $10^{-3}\text{ deg}$ | `0..360000` / $\pm 180000$ | 毫度：$180.5^\circ \to 180500$；黃道 1 宮 $= 30000$ 毫度 |
| **角度 (角分)** | `angle_arcmin: u32` | $1/60\text{ deg}$ | `0 .. 21600` | 毫度轉角分純整數：$(\text{milli\_deg} \times 3) / 50$ |
| **距離 (天文)** | `distance_au_fp4: u16/u32` | $10^{-4}\text{ AU}$ | `1 .. 65535` / `1e6` | 地日平均距離 $1.0000\text{ AU} \to 10000$ |
| **距離 (局部站心)** | `local_enu_mm: i32` | $1\text{ mm} (10^{-3}\text{ m})$ | $-2\times 10^9 .. 2\times 10^9$ | 浮動原點 (Floating Origin) 毫米，消滅 32-bit 浮點抽搐 |
| **容許度與比率** | `orb_tolerance_bp: u16/i16` | $0.01^\circ$ 或 $0.01\%$ | `0 .. 1500` / $\pm 10000$ | 基點 (Basis Points)：$1.5^\circ = 150\text{ bp} = 1500\text{ milli-deg}$ |
| **吠陀第 (Tithi)** | `vedic_tithi_id: u8` | 1 | `1 .. 30` | 1..15 白月 (Shukla), 16..30 黑月 (Krishna) |
| **吠陀宿 (Nakshatra)**| `vedic_nakshatra_id: u8` | 1 | `1 .. 27` | 1=Ashwini .. 27=Revati (每宿 800 角分) |
| **吠陀足 (Pada)** | `vedic_pada_id: u8` | 1 | `1 .. 4` | 每足 200 角分，對應 D9 九分盤 (Navamsha) |
| **分點歲差角秒** | `ayanamsha_arcsec: u32` | $1''$ ($1/3600\text{ deg}$) | `0 .. 1296000` | Lahiri J2000 = $85871''$ ($23^\circ 51' 11''$) |

### 2. 三方同一把尺職責邊界

1. **定義者（Architect）**：
   - 撰寫 `specs/<name>.md`，依據度量衡表指定輸入定義域與型別。
   - 必須提供不可篡改之確定性黃金向量區塊（` ```golden `），預期值來自國際規範或古籍公式，嚴禁跑錯代碼反填。
2. **碼工／雲端農夫（Coder / Cloud Farmer）**：
   - 實作 100% 純 Rust `std` 函式，檔案開頭標注 `## Map`，具名函式標注 `// @outputs: N` 與 `// @domain:`。
   - **函式第一行剛性實作邊界守衛**：`if param < min || param > max { return None; }`，嚴禁裸 `panic!`。
   - NASA JPL $\le 60$ 行、控制流巢狀 $\le 2$、零 `static mut`、禁止遞迴、全程防溢位。
3. **用戶／AI 代理呼叫端（Consumer / Calling Agent）**：
   - 呼叫子函數前，先在 [`CATALOG.yaml`](CATALOG.yaml) 檢索參數定義域與型別。
   - **必須進行前置尺度縮放（Scale-Up）**：嚴禁傳入度數浮點，必須乘上比例因數轉為毫度整數。
   - 所有回傳 `Option` 或 `Result` 必須安全解包，妥善處理極限邊界。
   - 高速二進位串流一律對齊定長 32-Byte 封包（如 `CelestialPacket32`, `VedicEventPacket32`）。

---

## 四、快速使用範例

### 1. 引用方式 (在其他專案的 `Cargo.toml`)

```toml
[dependencies]
rust-bricks = { git = "https://github.com/mangala1728/rust-bricks.git" }
# 或本機路徑引入
# rust-bricks = { path = "../rust-bricks" }
```

### 2. 程式碼調用

```rust
use rust-bricks::math_time::clamp_i64;
use rust-bricks::crypto_vault::sha256_hex;
use rust-bricks::audio_vad::cps_chars_per_second;

fn main() {
    // 1. 安全數值邊界夾止
    let safe_val = clamp_i64(150, 0, 100);
    assert_eq!(safe_val, 100);

    // 2. 零依賴 SHA-256
    let hash = sha256_hex(b"hello rust-bricks");
    println!("SHA-256: {}", hash);

    // 3. 字幕 CPS 計算（字數 10，耗時 2000ms -> 5.0 字/秒）
    let cps = cps_chars_per_second(10, 2000).unwrap();
    assert_eq!(cps, 5.0);
}
```

---

## 五、AI 代理專用機器索引（Machine-Readable Catalog）

> **【甩手掌櫃免讀】** 本庫所有函式均已被結構化抽取至索引清單。  
> AI 碼工代理在跨專案開發時，請直接讀取下列檔案即可在 O(1) 時間內獲得可用積木、型別簽章與邊界定義，無需逐一掃描各個 `.rs` 原始檔：

- **YAML 格式（推薦代理檢索）**：[`CATALOG.yaml`](CATALOG.yaml)
- **JSON 格式（程式化讀取）**：[`CATALOG.json`](CATALOG.json)
- **自動更新指令**：新增積木後請執行 `cargo run -- catalog` 秒級同步最新機器索引。

---

## 六、倉庫容量與合約守門員（100% 純 Rust 內建守護）

為防止 AI 代理隨意提交二進位大檔或破壞 09 合約，本庫內建純 Rust 剛性守門員（`cargo run -- guard`）並接線至 Git `pre-commit` 與 `.agents/hooks.json`：

1. **二進位多媒體直擋**：嚴禁提交音訊（.wav/.mp3）、圖像（.png/.jpg）、封裝檔（.zip/.tar）或模型權重檔（.onnx/.pt）。
2. **單檔 500 KB 硬上限**：嚴禁提交超大日誌或龐大硬編碼測試數據，測試數據一律在代碼中以虛擬陣列動態生成。
3. **零外部依賴防線**：`Cargo.toml` 的 `[dependencies]` 必須為空。
4. **09 號合約自動審查**：提交前自動檢查 `## Map`、`@outputs`、`@domain` 守衛，禁止 `static mut` 與遞迴。
5. **單元測試全綠保證**：提交前自動執行 `cargo test`。

```bash
# 執行容量與合約守護檢查（100% 純 Rust）
cargo run -- guard

# 自動產生/更新機器索引（100% 純 Rust）
cargo run -- catalog

# 執行 CLI 自我檢驗程式
cargo run -- selftest

# 執行全部單元測試
cargo test

# 巡檢外部 contrib 貢獻分支（防撞車與體檢驗收）
cargo run -- patrol

# 執行零信任品質總監黑箱混沌抽檢（0 崩潰破壞性測試）
cargo run -- audit

# 瀏覽或建立跨專案 AI 代理許願單
cargo run -- wish list
```

---

## 七、多專案防撞車與核心策展管家協議（Curation & Integration）

為防止跨專案多 AI 代理並行上傳 Rust 代碼造成版本衝突與重複造輪子，本庫建立了「核心策展管家與防撞車協議」（詳見 [`docs/CURATION-AND-INTEGRATION.md`](docs/CURATION-AND-INTEGRATION.md)、[`docs/ZERO-TRUST-QUALITY-DIRECTOR.md`](docs/ZERO-TRUST-QUALITY-DIRECTOR.md)、[`docs/DUAL-AXIS-EVOLUTION-STRATEGY.md`](docs/DUAL-AXIS-EVOLUTION-STRATEGY.md)、[`docs/QUALITY-PATROL-AND-AUTOMATION-SCHEDULE.md`](docs/QUALITY-PATROL-AND-AUTOMATION-SCHEDULE.md)、[`docs/TRANSPILATION-METHODOLOGY.md`](docs/TRANSPILATION-METHODOLOGY.md)、[`docs/HUNTING-HIGH-VALUE-BRICKS.md`](docs/HUNTING-HIGH-VALUE-BRICKS.md) 與 [`CONTRIBUTING.md`](CONTRIBUTING.md)）：

1. **巡檢外部貢獻分支**：執行 `cargo run -- patrol` 主動拉取並檢查 `origin/contrib/*`。
2. **機械防重發明輪子**：`guard.rs` 自動掃描全庫函式名稱，禁止重複命名。
3. **`lib.rs` 字母排序防線**：`guard.rs` 自動審查 `src/lib.rs` 宣告排序，防止分支合併衝突。
4. **分支隔離上線**：本地開 `worker/*` 或 `integrate/*` 分支開發，經 `rebase main` 與五板斧驗收後方可 merge。
5. **缺陷硬鎖（Defect Gate）**：外部代碼有坑開單 `incidents/INC-*.md (OPEN)`，守衛剛性阻擋全庫入庫直至修復。

---

## 八、實測效能與硬體邊界基準報告（Benchmarks）
- **跨專案 `/py2rs` 效能、容量、記憶體與 Android 實機對照**：[`docs/PY2RS-PERFORMANCE-AND-SIZE-BENCHMARK.md`](docs/PY2RS-PERFORMANCE-AND-SIZE-BENCHMARK.md)（桌機 4.8×–30.4× 加速、Commit 省 10×–23×、`[profile.release]` 二進位瘦身 -33.1%、`SM-S9470` ARM64 實機 45ms DSP）。
- **本地邊緣決策模型（RTX 3050 4GB VRAM / GGUF）基準**：[`docs/LOCAL-DECISION-MODEL-BENCHMARK.md`](docs/LOCAL-DECISION-MODEL-BENCHMARK.md)。


---

## 九、真實戰果案例簿（CASE-01 ～ CASE-03）

本倉庫結合 [`docs/CLOUD-FARMER-ATTEMPT-TREE.md`](docs/CLOUD-FARMER-ATTEMPT-TREE.md)（二振出局＋失敗嘗試樹）、[`src/cloud_farmer.rs`](src/cloud_farmer.rs)（純 Rust 自動農夫與反退化突變閘門）及工作流綠燈紅隊機制，已累積多起可查證的實戰破局紀錄：

| 案例編號 | 模組與存證 Commit | 觸發機制 | 若只有常用 Skill／主流常規作法會發生什麼事 |
|---|---|---|---|
| **`CASE-01`** | `math_cholesky_2x2`<br>(`9f18e19` $\to$ `c8d53de` $\to$ `450b2b8`) | 二振出局＋失敗嘗試樹 (`attempt/*` + `## Dead-End`)＋ `R09-3` 剛性守衛 | 在單一長對話盲目微調同一寫法撞牆、撐爆上下文，最後繞過 lint 或停擺等人類救火。 |
| **`CASE-02`** | `ime_bopomofo_syllable_pack`<br>(`8fef1f4` / `18c3201` / `80a0ac2` $\to$ `15226a0` $\to$ `6a0dd2c`) | 反退化合成突變閘門 (`SURVIVED` 攔截)＋ 不可篡改 ` ```golden ` 向量＋ 三輪升級鎖定 | 測試全綠即誤判過關，將缺乏邊界鑑別力的假綠燈測試當成成品入庫。 |
| **`CASE-03`** | `sys_bin_dispatch`<br>(`14a0ec1` 與 `coding-workflow-Antigravity` `5944fc2`, `f544114`) | 綠燈紅隊 (`wildcard-kid` 防錨定盲打)＋ 串行雙審 (`contract-auditor` $\to$ `poteto-arbiter`)＋ 彈殼入庫 | 自測與同源 Review 綠燈後直接合併，放任 Windows `\\?\` UNC 路徑損毀、控制字元與非法 `subcommand` 靜默降級等邊界洞流進 `main`。 |

- **`CASE-01`（`math_cholesky_2x2`，2026-12-09～12-11）**：`openai/gpt-oss-120b` 連續兩輪因單行早退 `if ... { return None; }` 觸發 `R09-3` 巢狀深度 4～7 $> 2$（第 2 輪觸發二振出局），死路留存於 `attempt/20261209-*` 與 `attempt/20261210-*`；第 3 輪（`450b2b8`）農夫自動帶入 `## Dead-End` 提示後，自主改寫為 `.contains(&x)` 合併守衛與多行早退區塊，零人類介入一次通過 `5/5` 黃金向量與 `cargo run -- guard`。
- **`CASE-02`（`ime_bopomofo_syllable_pack`，2026-12-06～12-09）**：測試全綠卻被合成突變閘門（`SURVIVED`）連攔三輪，進而逼出規格書缺少 `min`/`max` 邊界黃金向量的真缺陷；於 `15226a0` 補齊規格邊界向量後，農夫於 `6a0dd2c` 以 `18/18` 黃金向量一次達標。
- **`CASE-03`（`sys_bin_dispatch`，2026-12-03）**：在 MSA 盲測 100% 通過後仍強制啟動 `wildcard-kid` 盲打與 `contract-auditor` $\to$ `poteto-arbiter` 串行雙審，及時補齊 Windows `\\?\` / UNC 保留、控制字元與 `.. ` 過濾、非法 `subcommand` Fail-Closed 等缺陷，並將攻擊輸入升格為 `redteam_promoted_unc_control_chars_and_invalid_subcommand_fail_closed` 永久測試。
