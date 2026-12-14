/*
 * figspec_sorting.h —— 分选 SDK 的纯 C ABI（供 C# 主程序 P/Invoke）
 *
 * 定位：只做「分选」——黑白校准系数、整数波段网格、模型加载、逐帧/逐像素分类。
 *       相机取帧由相机 SDK 的 C ABI（FigSpec.Camera.C）负责，宿主把帧交给这里。
 *
 * 典型调用顺序（宿主 C#）：
 *   fs_sorting_init()
 *   fs_sorting_load_model(<.fsmodel>)
 *   fs_sorting_load_calibration(<.figspecwhite>, <.figspecblack>)
 *   fs_sorting_set_camera_wavelengths(<当前相机波长>)      // 整数化模型需要
 *   fs_sorting_classify_frame(<band-major float 帧>, samples, bands, outLabels, cap)
 */
#ifndef FIGSPEC_SORTING_ABI_H
#define FIGSPEC_SORTING_ABI_H

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32)
#if defined(FIGSPEC_SORTING_EXPORT)
#define FSS_API __declspec(dllexport)
#else
#define FSS_API __declspec(dllimport)
#endif
#else
#define FSS_API __attribute__((visibility("default")))
#endif

    /* ---------------------------- 生命周期 ---------------------------- */
    FSS_API int fs_sorting_version(char *buf, int cap);
    /*
     * 初始化 / 释放分选状态（模型、校准系数、重采样计划、显示参数、样本区间）。
     *
     * ⚠ 这两个函数**不碰相机**（早期 fs_sorting_init 里夹了一句关相机，
     *   导致「创建一个分选引擎实例」就会把宿主正在采集的相机打断 ——
     *   现象：点开始分选后相机立刻 Closed、StartGrab 被跳过、实时画面出不来）。
     *   相机只由 fs_sorting_camera_* 管理，二者互不干涉。
     *
     * ⚠ 分选状态是**进程级单例**：同时只应存在一个分选引擎实例，
     *   新的 init 会覆盖上一个实例加载的模型/校准。
     */
    FSS_API int fs_sorting_init(void);
    FSS_API void fs_sorting_shutdown(void);
    FSS_API int fs_sorting_last_error(char *buf, int cap);

    /* ------------------------------ 配置 ------------------------------ */
    /* 加载模型(.fsmodel)；返回 0 成功 */
    FSS_API int fs_sorting_load_model(const char *model_path, char *err, int cap);
    /* 加载黑白校准(.figspecwhite/.figspecblack)，内部推导 K/B；black 可为 nullptr/空串 */
    FSS_API int fs_sorting_load_calibration(const char *white_path, const char *black_path,
                                            char *err, int cap);
    /* 设置当前相机波长（整数化模型据此构建重采样计划）；返回 0 成功 */
    FSS_API int fs_sorting_set_camera_wavelengths(const float *wavelengths, int count, char *err, int cap);
    /* 设置参与分选的样本区间（0 基、含两端）；不调用则用模型自带区间 */
    FSS_API int fs_sorting_set_sample_range(int start_index, int end_index, char *err, int cap);
    /*
     * 设置伪彩图显示参数（对齐 C# CameraDisplayOption）。
     *
     * 参数顺序是 **R,G,B**（与 C# CameraDisplayOption 的属性顺序无关，请按签名传）。
     * 通道索引是**源（相机）波段索引**，不是模型网格索引。
     * 阈值为 0 到 1 的量纲（宿主播入时通常由相机设置里的 ImgThreshold 除以 100 得到）。
     *
     * 典型取法（CppSortingBackend 即如此）：
     *   fs_sorting_set_display(camSet.ImgR, camSet.ImgG, camSet.ImgB, thrR, thrG, thrB, ...)
     */
    FSS_API int fs_sorting_set_display(int img_r, int img_g, int img_b,
                                       float thr_r, float thr_g, float thr_b,
                                       char *err, int cap);

    /* --------------------------- 算法信息 / 光谱角 --------------------------- */
    /*
     * 分选算法由**模型文件**决定（C# 建模时选择），运行时只读：
     *   0 = PLS-DA（偏最小二乘判别，历史默认）
     *   1 = SAM / 光谱角（Spectral Angle Mapper）
     * 旧模型文件没有该字段 → 按 0 处理（零回归）。
     */
    FSS_API int fs_sorting_get_algorithm(void);

    /* 算法名（UTF-8）："PLS-DA" / "SAM"；返回写入长度 */
    FSS_API int fs_sorting_get_algorithm_name(char *buf, int cap);

    /* ------------------------------------------------------------------
     * 诊断：最近一次整帧分选的**扣底判据实测值**（UTF-8 文本，返回写入长度）。
     *
     * 为什么需要它：现场"实时分选 100% 判背景（标签全 255）"，而**同一模型同一帧**
     * 在 C# 引擎里能正常命中。两侧判定逻辑同源，差异只能在数值上 ——
     * 但 native 的 stderr 宿主捕获不到（GUI 程序无控制台），只读代码又无法定论。
     * 因此把内核实测值回传，由宿主写进日志。
     *
     * 判读：扣底判据为 bgBase1 <= kdSum <= bgBase2 → 判背景。
     *   · bands 应等于**帧的原始波段数**（如 200）。若等于模型网格数（如 801），
     *     则"求和按 200 个波段、阈值却按 801 算"，基数不一致。
     */
    FSS_API int fs_sorting_last_bg_stats(char *buf, int cap);

    /* 诊断：最近一次整帧分选的**分阶段耗时**（文本，UTF-8），写入 buf，返回字符数。
     *
     * 为什么需要：CUDA 路径此前只有总吞吐（px/s），上传/内核/回读混在一起，只能靠推理
     * 猜瓶颈（现场已因"只读代码"误判过一次）。拆开后一次采集即可判定优化方向。
     *
     * 内容示例：
     *   上传=0.281ms 内核=1.902ms 回读=0.031ms 上传+内核+回读=2.214ms
     *   samples=640 bands=200 feature=801 blocks=80 smem/block=60.0KB
     *
     * 判读：
     *   · 上传占比高 → pinned + 流重叠；  · 内核占比高 → occupancy/访存方向；
     *   · 回读占比高 → 改批量回读。
     *   smem/block 大 + feature 大 → 每 SM 可能只放得下 1 个 block（occupancy 受限）。
     *
     * 三段为**串行**统计（内核段含 cudaDeviceSynchronize），之和≈单帧真实耗时。
     * 尚未跑过 GPU 分选时返回 "(尚未跑过 GPU 整帧分选)"。
     * 仅在 C++ 引擎且实际走 GPU 后端时有意义（CPU 后端不填充）。 */
    FSS_API int fs_sorting_last_gpu_timing(char *buf, int cap);

    /* 类别数（PLS 子模型数或 SAM 参考光谱数）；未加载模型返回 0 */
    FSS_API int fs_sorting_class_count(void);

    /* 读取第 index 个类别：class_id/color 可为 NULL；threshold 输出该类阈值
       （SAM=角度阈值(度)，<=0 表示继承全局；PLS=判别阈值） */
    FSS_API int fs_sorting_get_class_info(int index, int *class_id, int *color, float *threshold);

    /*
     * 覆盖模型里的全局光谱角阈值 θmax（度）。语义与模型一致：
     *   某类别自带阈值(>0)时优先用该类的，其余类别用这里的全局值。
     * 传 <=0 等于"不判定"（整幅图都不会命中），需要关闭判定请直接不调用或加载别的模型。
     */
    FSS_API int fs_sorting_set_sam_max_angle(float degrees);

    /* 当前生效的全局光谱角阈值(度)；非 SAM 模型返回 -1 */
    FSS_API int fs_sorting_get_sam_max_angle(float *degrees);

    /*
     * 单像素光谱角（调试/二次开发用）：bands 为**已校正**的光谱（长度 = 模型波段网格）。
     * 内部按模型的 整数化重采样+预处理 链路处理后再与各类参考光谱比较，
     * 因此可与 fs_sorting_classify_pixel 的结果互相印证。
     * out_label: 0=未命中 255=背景 其它=类别ID；out_angle: 最小夹角(度，无有效类别时 -1)。
     */
    FSS_API int fs_sorting_classify_pixel_sam(const float *bands, int band_count,
                                              int *out_label, float *out_angle);

    /* --------------------------- 后端 / GPU 能力 --------------------------- */
    /*
     * 分选后端（执行整帧分选的设备）：
     *   0 = CPU 单线程
     *   1 = CPU 多核并行（方案 A）—— **默认与正确性基线**
     *   2 = GPU / CUDA（方案 B）—— 编译期可选、运行期可切
     *
     * 一致性契约：
     *   - 标签 / 背景 / 伪彩图：CPU 与 GPU **逐字节一致**（有测试 [24] 守着）；
     *   - 分数（PLS 得分 / SAM 夹角）：允许极小容差（acos/sqrt 末位差异），实测见交付说明；
     *   - GPU 不可用（未编译 / 无 N 卡 / 模型超出内核上限 / 显存不足 / 内核报错）时
     *     **自动回退 CPU 并行**，并可通过 fs_sorting_gpu_fallback_reason 查到确切原因，
     *     绝不会静默给出错误结果。
     */
    FSS_API int fs_sorting_gpu_compiled(void);
    FSS_API int fs_sorting_gpu_available(void);

    /* 能力与状态快照。任一输出参数可为 NULL（UTF-8，返回写入长度）。
     *   out_reason 用 fs_sorting_gpu_fallback_reason 的同一套码值 */
    FSS_API int fs_sorting_gpu_info(char *device_name, int name_cap,
                                    int *compute_major, int *compute_minor,
                                    int *driver_version, int *runtime_version,
                                    long long *memory_bytes, int *out_reason);

    /* 上一次回退原因码；out_text 可为 NULL。返回码值本身 */
    FSS_API int fs_sorting_gpu_fallback_reason(char *out_text, int cap);

    /*
     * 设置后端偏好：
     *   0=Auto（默认，有可用 GPU 就用 GPU）  1=强制 CPU  2=强制 GPU（不满足则失败并回退）
     * 返回生效值；<0 表示入参非法。
     */
    FSS_API int fs_sorting_set_backend(int mode);
    FSS_API int fs_sorting_get_backend(void);

    /* 上一次整帧**实际**使用的后端（BackendKind 数值）；未跑过返回 CPU 单线程 */
    FSS_API int fs_sorting_active_backend(void);

    /* 丢弃 GPU 侧常驻数据（模型/校准切换时可选调用；不调用也会自动重建） */
    FSS_API void fs_sorting_gpu_reset(void);

    /* ------------------------------ 推理 ------------------------------ */
    /* 单像素：bands 为按波段顺序的原始值；out_label: 0=未命中 255=背景 其它=类别ID */
    FSS_API int fs_sorting_classify_pixel(const float *bands, int band_count, int *out_label);
    /* 整帧：bandMajor 布局 [band][sample]，长度 = samples*bands；outLabels 长度 = samples */
    FSS_API int fs_sorting_classify_frame(const float *band_major, int samples, int bands,
                                          unsigned char *out_labels, int out_cap);
    /*
     * 整帧 + 伪彩图：out_bgr 布局 [sample*3 + 0..2] = B,G,R（对齐 C# imageData），
     * 长度需 >= samples*3；与 C# 一致：区间外像素标签 0 且伪彩 0，
     * 扣底像素保留伪彩（标 255），命中类别像素用类别颜色覆盖。
     */
    FSS_API int fs_sorting_classify_frame_bgr(const float *band_major, int samples, int bands,
                                              unsigned char *out_labels, int out_cap,
                                              unsigned char *out_bgr, int bgr_cap);

    /* ------------------------------ 相机（可选） ------------------------------ */
    /*
     * 仅在编译时开启相机支持（CMake: -DSORTING_WITH_CAMERA=ON）后才有真实行为：
     *   - 开启：可直接枚举/打开/采集相机（FX-18/19 等），链接厂商发布的成品相机 SDK
     *   - 未开启：fs_sorting_camera_available() 返回 0，其余相机函数返回 -1 并给出提示
     *
     * ⚠ 相机 SDK 的帧回调是**进程级静态**的，因此一个进程同时只用一台相机。
     * ⚠ 帧回调在相机采集线程上执行，里面**不要**做耗时操作（否则会出现黑条纹）。
     */
    FSS_API int fs_sorting_camera_available(void);

    /* 枚举相机：dir 为空则用 exe 所在目录；返回相机数量，<0 失败 */
    FSS_API int fs_sorting_camera_search(const char *figspecinf_dir, char *err, int cap);
    FSS_API int fs_sorting_camera_count(void);
    /* 相机序列号（对齐相机 SDK 的 InstrumentSN）；返回写入长度 */
    FSS_API int fs_sorting_camera_serial_number(int index, char *buf, int cap);

    /* 连接与采集：返回 0 成功 */
    FSS_API int fs_sorting_camera_open(int index, char *err, int cap);
    FSS_API int fs_sorting_camera_close(void);
    FSS_API int fs_sorting_camera_is_open(void);
    /* 是否正在采集（1=是） */
    FSS_API int fs_sorting_camera_is_grabbing(void);
    FSS_API int fs_sorting_camera_start_grab(char *err, int cap);
    FSS_API int fs_sorting_camera_stop_grab(void);

    /* 尺寸（打开相机后可用） */
    FSS_API int fs_sorting_camera_size(int *samples, int *bands);

    /* 参数：返回 0 成功，-1 失败（相机不支持或未打开） */
    FSS_API int fs_sorting_camera_set_pixel_format(int format);         /* 8/10/12/14/16 */
    FSS_API int fs_sorting_camera_set_sample_binning(int binning);      /* 1/2/4/8 */
    FSS_API int fs_sorting_camera_set_band_binning(int binning);        /* 1/2/4/8 */
    FSS_API int fs_sorting_camera_set_exposure_time(float micro_seconds);
    FSS_API int fs_sorting_camera_set_frame_rate(float fps);
    FSS_API int fs_sorting_camera_set_gain(float gain);   /* 0=高增益 1=中增益 2=低增益 */
    /* 触发模式 0=Off 1=Software 2=Line1 3=Line2 */
    FSS_API int fs_sorting_camera_set_trigger_mode(int mode);
    /* 触发极性 0=上升沿 1=下降沿 2=高电平 3=低电平 4=任意沿 */
    FSS_API int fs_sorting_camera_set_trigger_activation(int activation);
    /* 相机后端版本串（打开相机后有效）；返回写入长度 */
    FSS_API int fs_sorting_camera_version(char *buf, int cap);

    /*
     * 通用参数访问：param 用 EnumParamType 值（相机 SDK 头文件的编号，**含 None=0**）
     *   1=TriggerMode 2=TriggerActivation 3=PixelFormat 4=BandBinning 5=SampleBinning
     *   6=BandROI 7=ExposureMode 8=ExposureTime 9=AcquisitionFrameRate 10=Gain
     *   11=SampleDirection 12=BandDirection 13=Samples 14=Bands 15=Wavelength
     * 目的：让宿主（C# 主程序）能把相机参数填进自己的参数面板模型（含上下限与枚举候选值）。
     *
     * ⚠ C# 侧 Cameras.EnumParamType 是 **0 基且没有 None**
     *   （0=TriggerMode … 12=Samples 13=Bands 14=Wavelength），与本编号**整体差 1**；
     *   适配层（CSharpCameraChannel）需做 -1 换算，否则参数会读错位置。
     * ⚠ 6=BandROI 不是整数参数（它是含多个 BandZone 的结构体），
     *   get/set_int_param 会返回 -1，请改用 fs_sorting_camera_get_band_roi / set_band_zone。
     */

    /* 整数/枚举型：min/max/inc/value 任一可为 NULL；
       items 为枚举型参数的候选值（如 PixelFormat 的 8/10/12/14/16），item_cap=0 表示不取 */
    FSS_API int fs_sorting_camera_get_int_param(int param, int *min, int *max, int *inc, int *value,
                                                int *items, int item_cap, int *item_count);
    FSS_API int fs_sorting_camera_set_int_param(int param, int value);

    /* 浮点型（ExposureTime / AcquisitionFrameRate / Gain） */
    FSS_API int fs_sorting_camera_get_float_param(int param, float *min, float *max, float *value);
    FSS_API int fs_sorting_camera_set_float_param(int param, float value);

    /* 波长表(nm)：which 0=全部可选(Items) 1=当前波长表(Value)；
       返回实际个数（> cap 表示截断；-1 表示不可用） */
    FSS_API int fs_sorting_camera_get_wavelengths(int which, float *buf, int cap);

    /*
     * 波段 ROI（BandROI 是结构体而非整数参数，故单独提供）。
     * 相机 SDK 的 BandZone = Index / Enable / Offset / Size（后两个是带 min/max/inc 的整数），
     * 这里已扁平化为 POD，C# 侧可用 [StructLayout(Sequential)] 直接 marshal。
     */
    typedef struct fs_camera_band_zone
    {
        int index;        /* 区域序号 */
        int enable;       /* 0=否 1=是 */

        int offset_value; /* 起始波段索引（启用时有效，否则参考 offset_min） */
        int offset_min;
        int offset_max;
        int offset_inc;

        int size_value;   /* 波段宽度（启用时有效，否则参考 size_min） */
        int size_min;
        int size_max;
        int size_inc;
    } fs_camera_band_zone;

    /* 读取波段 ROI：zones 先清空再填入。
       *zone_count 写入实际区域数（可能 > zone_cap，此时只回填前 zone_cap 个）。
       返回 0 成功；-1 失败（见 fs_sorting_last_error） */
    FSS_API int fs_sorting_camera_get_band_roi(fs_camera_band_zone *zones, int zone_cap, int *zone_count);

    /* 设置单个波段区域（按 index 定位，其余区域不变） */
    FSS_API int fs_sorting_camera_set_band_zone(const fs_camera_band_zone *zone);

    /*
     * 统一相机事件（一次注册覆盖全部；cb 传 NULL 注销）：
     *   1=Opened 2=Closed 3=GrabStarted 4=GrabStopped 5=ConnectionLost 6=ParamChanged
     * ⚠ 事件在相机 SDK 线程上触发，回调里只做转发/入队。
     */
    typedef void (__cdecl *fs_camera_event_cb)(int event_type, void *user);
    FSS_API int fs_sorting_camera_set_event_callback(fs_camera_event_cb cb, void *user);

    /*
     * 帧回调（传 cb=nullptr 注销）。
     * ⚠ data 的有效长度是 **byte_size**（相机 SDK 的帧实际字节数），
     *   **不要**用 samples*bands*每像素字节数 推算：实测参数上报的光谱通道数(Bands)
     *   与整帧实际长度可能差 1（报 200 而实际 201 个波段），按推算拷贝会让整帧错位，
     *   图像表现为周期性彩色横纹。宿主拷贝时请以 byte_size 为准。
     */
    typedef void (*fs_camera_frame_cb)(const char *data, int byte_size, int samples, int bands,
                                       int pixel_format, long long frame_index, void *user);
    FSS_API int fs_sorting_camera_set_frame_callback(fs_camera_frame_cb cb, void *user);

#ifdef __cplusplus
}
#endif

#endif /* FIGSPEC_SORTING_ABI_H */
