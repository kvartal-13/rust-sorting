/*
 * figspec_sorting.h — чистый C ABI SDK сортировки (для P/Invoke из основного приложения на C#)
 *
 * Назначение: только «сортировка» — коэффициенты чёрно-белой калибровки, целочисленная сетка
 *             спектральных полос, загрузка модели, классификация покадрово/попиксельно.
 *             Захват кадров камеры выполняет C ABI SDK камеры (FigSpec.Camera.C); хост передаёт кадр сюда.
 *
 * Типичный порядок вызовов (хост C#):
 *   fs_sorting_init()
 *   fs_sorting_load_model(<.fsmodel>)
 *   fs_sorting_load_calibration(<.figspecwhite>, <.figspecblack>)
 *   fs_sorting_set_camera_wavelengths(<текущие длины волн камеры>)      // нужно для целочисленной модели
 *   fs_sorting_classify_frame(<band-major кадр float>, samples, bands, outLabels, cap)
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

    /* --------------------------- жизненный цикл --------------------------- */
    FSS_API int fs_sorting_version(char *buf, int cap);
    /*
     * Инициализация / освобождение состояния сортировки (модель, коэффициенты калибровки,
     * план передискретизации, параметры отображения, диапазон образцов).
     *
     * ⚠ Эти функции **не трогают камеру** (в ранней версии fs_sorting_init была строка
     *   отключения камеры, из-за которой «создание экземпляра движка сортировки» прерывало
     *   захват камеры хостом. Симптом: после нажатия «начать сортировку» камера сразу
     *   переходит в Closed, StartGrab пропускается, живое изображение не появляется).
     *   Камерой управляет только fs_sorting_camera_*; эти части не влияют друг на друга.
     *
     * ⚠ Состояние сортировки — **синглтон уровня процесса**: одновременно должен существовать
     *   только один экземпляр движка сортировки; новый init перезаписывает модель/калибровку,
     *   загруженные предыдущим экземпляром.
     */
    FSS_API int fs_sorting_init(void);
    FSS_API void fs_sorting_shutdown(void);
    FSS_API int fs_sorting_last_error(char *buf, int cap);

    /* ------------------------------ конфигурация ------------------------------ */
    /* Загрузка модели (.fsmodel); возвращает 0 при успехе */
    FSS_API int fs_sorting_load_model(const char *model_path, char *err, int cap);
    /* Загрузка чёрно-белой калибровки (.figspecwhite/.figspecblack);
       внутри выводит K/B; black может быть nullptr/пустой строкой */
    FSS_API int fs_sorting_load_calibration(const char *white_path, const char *black_path,
                                            char *err, int cap);
    /* Установка текущих длин волн камеры (по ним целочисленная модель строит план
       передискретизации); возвращает 0 при успехе */
    FSS_API int fs_sorting_set_camera_wavelengths(const float *wavelengths, int count, char *err, int cap);
    /* Установка диапазона образцов, участвующих в сортировке (индексация с 0, включительно
       с обеих сторон); если не вызывать — используется диапазон из модели */
    FSS_API int fs_sorting_set_sample_range(int start_index, int end_index, char *err, int cap);
    /*
     * Установка параметров отображения псевдоцветного изображения
     * (в соответствии с C# CameraDisplayOption).
     *
     * Порядок параметров — **R,G,B** (не зависит от порядка свойств C# CameraDisplayOption;
     * передавайте согласно сигнатуре).
     * Индексы каналов — это индексы **исходных (камерных) спектральных полос**,
     * а не индексы сетки модели.
     * Порог имеет размерность от 0 до 1 (при передаче из хоста обычно получается делением
     * ImgThreshold из настроек камеры на 100).
     *
     * Типичный способ вызова (именно так делает CppSortingBackend):
     *   fs_sorting_set_display(camSet.ImgR, camSet.ImgG, camSet.ImgB, thrR, thrG, thrB, ...)
     */
    FSS_API int fs_sorting_set_display(int img_r, int img_g, int img_b,
                                       float thr_r, float thr_g, float thr_b,
                                       char *err, int cap);

    /* --------------------- информация об алгоритме / спектральный угол --------------------- */
    /*
     * Алгоритм сортировки определяется **файлом модели** (выбирается при моделировании в C#),
     * во время выполнения доступен только для чтения:
     *   0 = PLS-DA (дискриминантный анализ методом частичных наименьших квадратов,
     *       исторически по умолчанию)
     *   1 = SAM / спектральный угол (Spectral Angle Mapper)
     * В старых файлах модели это поле отсутствует → обрабатывается как 0 (обратная совместимость).
     */
    FSS_API int fs_sorting_get_algorithm(void);

    /* Имя алгоритма (UTF-8): "PLS-DA" / "SAM"; возвращает длину записанных данных */
    FSS_API int fs_sorting_get_algorithm_name(char *buf, int cap);

    /* ------------------------------------------------------------------
     * Диагностика: **измеренные значения критерия вычитания фона** последней покадровой
     * сортировки (текст UTF-8, возвращает длину записанных данных).
     *
     * Зачем это нужно: на объекте наблюдалось «100% кадров в реальном времени определяются
     * как фон (все метки 255)», при этом **та же модель и тот же кадр** в движке C#
     * распознавались нормально. Логика определения на обеих сторонах одна и та же,
     * различие может быть только в числах — но stderr из native-кода хост не перехватывает
     * (у GUI-программы нет консоли), а чтение кода не даёт окончательного ответа.
     * Поэтому измеренные значения ядра возвращаются хосту для записи в журнал.
     *
     * Толкование: критерий вычитания фона — bgBase1 <= kdSum <= bgBase2 → считается фоном.
     *   · bands должен равняться **исходному числу полос кадра** (например, 200). Если он равен
     *     числу узлов сетки модели (например, 801), то «суммирование идёт по 200 полосам,
     *     а порог считается по 801» — несовпадение базиса.
     */
    FSS_API int fs_sorting_last_bg_stats(char *buf, int cap);

    /* Диагностика: **поэтапные затраты времени** последней покадровой сортировки
     * (текст UTF-8), записываются в buf, возвращает число символов.
     *
     * Зачем это нужно: раньше для пути CUDA была только общая пропускная способность (px/s),
     * а загрузка/ядро/обратное чтение были смешаны, и узкое место приходилось угадывать
     * (на объекте уже была одна ошибка из-за «чтения только кода»). После разделения
     * достаточно одного захвата, чтобы определить направление оптимизации.
     *
     * Пример содержимого:
     *   загрузка=0.281ms ядро=1.902ms обратное чтение=0.031ms загрузка+ядро+чтение=2.214ms
     *   samples=640 bands=200 feature=801 blocks=80 smem/block=60.0KB
     *
     * Толкование:
     *   · высокая доля загрузки → pinned + перекрытие потоков;
     *   · высокая доля ядра → occupancy/доступ к памяти;
     *   · высокая доля обратного чтения → перейти на пакетное чтение.
     *   Большой smem/block + большой feature → на один SM может помещаться только 1 block
     *   (ограничение occupancy).
     *
     * Три этапа измеряются **последовательно** (этап ядра включает cudaDeviceSynchronize),
     * их сумма ≈ реальное время одного кадра.
     * Если покадровая GPU-сортировка ещё не выполнялась, возвращается сообщение об этом.
     * Имеет смысл только для C++ движка и при фактическом использовании GPU-бэкенда
     * (CPU-бэкенд его не заполняет). */
    FSS_API int fs_sorting_last_gpu_timing(char *buf, int cap);

    /* Число классов (число подмоделей PLS или опорных спектров SAM);
       если модель не загружена, возвращает 0 */
    FSS_API int fs_sorting_class_count(void);

    /* Чтение класса с индексом index: class_id/color могут быть NULL; threshold выводит порог класса
       (SAM = угловой порог (градусы), <=0 означает наследование глобального; PLS = дискриминантный порог) */
    FSS_API int fs_sorting_get_class_info(int index, int *class_id, int *color, float *threshold);

    /*
     * Переопределение глобального порога спектрального угла θmax (градусы) из модели.
     * Семантика совпадает с моделью:
     *   если у класса есть собственный порог (>0), используется он; для остальных классов
     *   используется глобальное значение отсюда.
     * Передача <=0 означает «не определять» (не будет попаданий на всём изображении);
     * чтобы отключить определение, просто не вызывайте функцию или загрузите другую модель.
     */
    FSS_API int fs_sorting_set_sam_max_angle(float degrees);

    /* Действующий глобальный порог спектрального угла (градусы); для не-SAM модели возвращает -1 */
    FSS_API int fs_sorting_get_sam_max_angle(float *degrees);

    /*
     * Спектральный угол одного пикселя (для отладки/вторичной разработки):
     * bands — **откалиброванный** спектр (длина = сетка полос модели).
     * Внутри обрабатывается по цепочке модели «целочисленная передискретизация + предобработка»,
     * затем сравнивается с опорными спектрами классов, поэтому результат можно сверять
     * с результатом fs_sorting_classify_pixel.
     * out_label: 0=нет попадания 255=фон прочее=ID класса; out_angle: минимальный угол
     * (градусы, -1 при отсутствии допустимых классов).
     */
    FSS_API int fs_sorting_classify_pixel_sam(const float *bands, int band_count,
                                              int *out_label, float *out_angle);

    /* --------------------------- бэкенд / возможности GPU --------------------------- */
    /*
     * Бэкенд сортировки (устройство, выполняющее покадровую сортировку):
     *   0 = CPU, один поток
     *   1 = CPU, многоядерный параллелизм (вариант A) — **по умолчанию и эталон корректности**
     *   2 = GPU / CUDA (вариант B) — выбирается при компиляции, переключается во время выполнения
     *
     * Контракт согласованности:
     *   - метки / фон / псевдоцветное изображение: CPU и GPU **побайтно идентичны**
     *     (это проверяет тест [24]);
     *   - оценки (баллы PLS / угол SAM): допускается очень малая погрешность
     *     (различие в последних разрядах acos/sqrt), фактические значения см. в пояснении к поставке;
     *   - если GPU недоступен (не скомпилирован / нет NVIDIA-карты / модель превышает лимиты ядра /
     *     недостаточно видеопамяти / ошибка ядра), выполняется **автоматический откат на CPU
     *     с параллелизмом**, а точную причину можно узнать через fs_sorting_gpu_fallback_reason;
     *     ошибочный результат никогда не выдаётся молча.
     */
    FSS_API int fs_sorting_gpu_compiled(void);
    FSS_API int fs_sorting_gpu_available(void);

    /* Снимок возможностей и состояния. Любой выходной параметр может быть NULL
     * (UTF-8, возвращает длину записанных данных).
     *   out_reason использует тот же набор кодов, что и fs_sorting_gpu_fallback_reason */
    FSS_API int fs_sorting_gpu_info(char *device_name, int name_cap,
                                    int *compute_major, int *compute_minor,
                                    int *driver_version, int *runtime_version,
                                    long long *memory_bytes, int *out_reason);

    /* Код причины последнего отката; out_text может быть NULL. Возвращает само значение кода */
    FSS_API int fs_sorting_gpu_fallback_reason(char *out_text, int cap);

    /*
     * Установка предпочтения бэкенда:
     *   0=Auto (по умолчанию, при наличии доступного GPU используется GPU)
     *   1=принудительно CPU  2=принудительно GPU (если невозможно — ошибка и откат)
     * Возвращает действующее значение; <0 означает недопустимый аргумент.
     */
    FSS_API int fs_sorting_set_backend(int mode);
    FSS_API int fs_sorting_get_backend(void);

    /* Бэкенд, **фактически** использованный для последнего полного кадра (значение BackendKind);
       если ещё не запускалось — возвращает CPU, один поток */
    FSS_API int fs_sorting_active_backend(void);

    /* Сброс постоянно хранящихся данных на стороне GPU (необязательный вызов при смене
       модели/калибровки; без вызова данные тоже пересоздаются автоматически) */
    FSS_API void fs_sorting_gpu_reset(void);

    /* ------------------------------ инференс ------------------------------ */
    /* Один пиксель: bands — исходные значения в порядке полос;
       out_label: 0=нет попадания 255=фон прочее=ID класса */
    FSS_API int fs_sorting_classify_pixel(const float *bands, int band_count, int *out_label);
    /* Полный кадр: раскладка bandMajor [band][sample], длина = samples*bands;
       длина outLabels = samples */
    FSS_API int fs_sorting_classify_frame(const float *band_major, int samples, int bands,
                                          unsigned char *out_labels, int out_cap);
    /*
     * Полный кадр + псевдоцветное изображение: раскладка out_bgr [sample*3 + 0..2] = B,G,R
     * (в соответствии с C# imageData), длина должна быть >= samples*3;
     * как в C#: пиксели вне диапазона получают метку 0 и псевдоцвет 0,
     * пиксели фона сохраняют псевдоцвет (метка 255), пиксели попавших классов
     * перекрываются цветом класса.
     */
    FSS_API int fs_sorting_classify_frame_bgr(const float *band_major, int samples, int bands,
                                              unsigned char *out_labels, int out_cap,
                                              unsigned char *out_bgr, int bgr_cap);

    /* ------------------------------ камера (опционально) ------------------------------ */
    /*
     * Реальное поведение возможно только при включённой на этапе компиляции поддержке камеры
     * (CMake: -DSORTING_WITH_CAMERA=ON):
     *   - включено: можно напрямую перечислять/открывать камеры/захватывать кадры (FX-18/19 и др.),
     *     используется готовый SDK камеры от производителя;
     *   - выключено: fs_sorting_camera_available() возвращает 0, остальные функции камеры
     *     возвращают -1 с пояснением.
     *
     * ⚠ Коллбэк кадра SDK камеры является **статическим на уровне процесса**, поэтому
     *   в одном процессе одновременно используется только одна камера.
     * ⚠ Коллбэк кадра выполняется в потоке захвата камеры; **не** выполняйте внутри него
     *   длительных операций (иначе появятся чёрные полосы).
     */
    FSS_API int fs_sorting_camera_available(void);

    /* Перечисление камер: если dir пуст, используется каталог exe; возвращает число камер, <0 — ошибка */
    FSS_API int fs_sorting_camera_search(const char *figspecinf_dir, char *err, int cap);
    FSS_API int fs_sorting_camera_count(void);
    /* Серийный номер камеры (соответствует InstrumentSN в SDK камеры); возвращает длину записанных данных */
    FSS_API int fs_sorting_camera_serial_number(int index, char *buf, int cap);

    /* Подключение и захват: возвращает 0 при успехе */
    FSS_API int fs_sorting_camera_open(int index, char *err, int cap);
    FSS_API int fs_sorting_camera_close(void);
    FSS_API int fs_sorting_camera_is_open(void);
    /* Идёт ли захват (1=да) */
    FSS_API int fs_sorting_camera_is_grabbing(void);
    FSS_API int fs_sorting_camera_start_grab(char *err, int cap);
    FSS_API int fs_sorting_camera_stop_grab(void);

    /* Размеры (доступны после открытия камеры) */
    FSS_API int fs_sorting_camera_size(int *samples, int *bands);

    /* Параметры: возвращает 0 при успехе, -1 при ошибке (камера не поддерживает или не открыта) */
    FSS_API int fs_sorting_camera_set_pixel_format(int format);         /* 8/10/12/14/16 */
    FSS_API int fs_sorting_camera_set_sample_binning(int binning);      /* 1/2/4/8 */
    FSS_API int fs_sorting_camera_set_band_binning(int binning);        /* 1/2/4/8 */
    FSS_API int fs_sorting_camera_set_exposure_time(float micro_seconds);
    FSS_API int fs_sorting_camera_set_frame_rate(float fps);
    FSS_API int fs_sorting_camera_set_gain(float gain);   /* 0=высокое усиление 1=среднее усиление 2=низкое усиление */
    /* Режим триггера 0=Off 1=Software 2=Line1 3=Line2 */
    FSS_API int fs_sorting_camera_set_trigger_mode(int mode);
    /* Полярность триггера 0=передний фронт 1=задний фронт 2=высокий уровень 3=низкий уровень 4=любой фронт */
    FSS_API int fs_sorting_camera_set_trigger_activation(int activation);
    /* Строка версии бэкенда камеры (действительна после открытия камеры); возвращает длину записанных данных */
    FSS_API int fs_sorting_camera_version(char *buf, int cap);

    /*
     * Универсальный доступ к параметрам: param — значение EnumParamType
     * (нумерация из заголовка SDK камеры, **включая None=0**)
     *   1=TriggerMode 2=TriggerActivation 3=PixelFormat 4=BandBinning 5=SampleBinning
     *   6=BandROI 7=ExposureMode 8=ExposureTime 9=AcquisitionFrameRate 10=Gain
     *   11=SampleDirection 12=BandDirection 13=Samples 14=Bands 15=Wavelength
     * Назначение: позволяет хосту (основному приложению C#) заносить параметры камеры
     * в собственную модель панели параметров (с границами и вариантами перечисления).
     *
     * ⚠ В C# Cameras.EnumParamType **начинается с 0 и не содержит None**
     *   (0=TriggerMode … 12=Samples 13=Bands 14=Wavelength), то есть **отличается на 1**
     *   от этой нумерации; адаптеру (CSharpCameraChannel) нужно вычитать 1,
     *   иначе параметры будут прочитаны не из тех позиций.
     * ⚠ 6=BandROI не является целочисленным параметром (это структура с несколькими BandZone);
     *   get/set_int_param вернут -1; используйте fs_sorting_camera_get_band_roi / set_band_zone.
     */

    /* Целочисленный/перечислимый тип: любой из min/max/inc/value может быть NULL;
       items — варианты значений перечислимого параметра (например, 8/10/12/14/16 для PixelFormat),
       item_cap=0 означает «не извлекать» */
    FSS_API int fs_sorting_camera_get_int_param(int param, int *min, int *max, int *inc, int *value,
                                                int *items, int item_cap, int *item_count);
    FSS_API int fs_sorting_camera_set_int_param(int param, int value);

    /* Тип с плавающей точкой (ExposureTime / AcquisitionFrameRate / Gain) */
    FSS_API int fs_sorting_camera_get_float_param(int param, float *min, float *max, float *value);
    FSS_API int fs_sorting_camera_set_float_param(int param, float value);

    /* Таблица длин волн (нм): which 0=все доступные (Items) 1=текущая таблица длин волн (Value);
       возвращает фактическое количество (> cap означает усечение; -1 означает недоступность) */
    FSS_API int fs_sorting_camera_get_wavelengths(int which, float *buf, int cap);

    /*
     * ROI полос (BandROI — структура, а не целочисленный параметр, поэтому предоставляется отдельно).
     * BandZone в SDK камеры = Index / Enable / Offset / Size (последние два — целые с min/max/inc),
     * здесь они уплощены в POD; на стороне C# можно маршалить напрямую через [StructLayout(Sequential)].
     */
    typedef struct fs_camera_band_zone
    {
        int index;        /* Номер области */
        int enable;       /* 0=нет 1=да */

        int offset_value; /* Начальный индекс полосы (действует при включении, иначе ориентируйтесь на offset_min) */
        int offset_min;
        int offset_max;
        int offset_inc;

        int size_value;   /* Ширина полосы (действует при включении, иначе ориентируйтесь на size_min) */
        int size_min;
        int size_max;
        int size_inc;
    } fs_camera_band_zone;

    /* Чтение ROI полос: zones сначала очищается, затем заполняется.
       *zone_count получает фактическое число областей (может быть > zone_cap;
       в этом случае заполняются только первые zone_cap).
       Возвращает 0 при успехе; -1 при ошибке (см. fs_sorting_last_error) */
    FSS_API int fs_sorting_camera_get_band_roi(fs_camera_band_zone *zones, int zone_cap, int *zone_count);

    /* Установка одной области полос (позиционирование по index, остальные области не меняются) */
    FSS_API int fs_sorting_camera_set_band_zone(const fs_camera_band_zone *zone);

    /*
     * Единое событие камеры (одна регистрация охватывает все; cb=NULL отменяет регистрацию):
     *   1=Opened 2=Closed 3=GrabStarted 4=GrabStopped 5=ConnectionLost 6=ParamChanged
     * ⚠ События возникают в потоке SDK камеры; в коллбэке выполняйте только пересылку/постановку в очередь.
     */
    typedef void (__cdecl *fs_camera_event_cb)(int event_type, void *user);
    FSS_API int fs_sorting_camera_set_event_callback(fs_camera_event_cb cb, void *user);

    /*
     * Коллбэк кадра (cb=nullptr отменяет регистрацию).
     * ⚠ Действительная длина data — **byte_size** (фактическое число байт кадра в SDK камеры);
     *   **не** вычисляйте её как samples*bands*число байт на пиксель: на практике число
     *   спектральных каналов (Bands) из отчёта параметров может отличаться от фактической длины
     *   полного кадра на 1 (сообщается 200, а фактически 201 полоса); копирование по расчёту
     *   приведёт к смещению всего кадра, что проявляется как периодические цветные горизонтальные полосы.
     *   Хост при копировании должен ориентироваться на byte_size.
     */
    typedef void (*fs_camera_frame_cb)(const char *data, int byte_size, int samples, int bands,
                                       int pixel_format, long long frame_index, void *user);
    FSS_API int fs_sorting_camera_set_frame_callback(fs_camera_frame_cb cb, void *user);

#ifdef __cplusplus
}
#endif

#endif /* FIGSPEC_SORTING_ABI_H */
