//! Demo library generator, used by `seed_demo` and by the welcome screen.
//! Mirrors the web app's sharded schema so the native build can open it too.

use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::{Connection, params};

struct PaperSeed {
    key: &'static str,
    id: &'static str,
    title: &'static str,
    year: i64,
    region: &'static str,
    exam_type: &'static str,
    grade: &'static str,
    questions: Vec<Q>,
}

struct Q {
    number: i64,
    qtype: &'static str,
    stem: &'static str,
    options: &'static [&'static str],
    analysis: &'static str,
    score: f64,
    difficulty: f64,
    chapter: &'static str,
    points: &'static [&'static str],
}

fn q(
    number: i64,
    qtype: &'static str,
    stem: &'static str,
    options: &'static [&'static str],
    analysis: &'static str,
    score: f64,
    difficulty: f64,
    chapter: &'static str,
    points: &'static [&'static str],
) -> Q {
    Q {
        number,
        qtype,
        stem,
        options,
        analysis,
        score,
        difficulty,
        chapter,
        points,
    }
}

pub fn seed(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    if path.exists() {
        anyhow::bail!("目标题库已存在：{}", path.display());
    }
    let conn =
        Connection::open(path).with_context(|| format!("创建题库失败：{}", path.display()))?;
    conn.execute_batch("PRAGMA journal_mode=DELETE;")?;

    let papers = demo_papers();
    let mut by_key: std::collections::BTreeMap<&str, Vec<&PaperSeed>> = Default::default();
    for p in &papers {
        by_key.entry(p.key).or_default().push(p);
    }

    for (key, list) in by_key {
        let p = format!("p_{key}");
        let q = format!("q_{key}");
        conn.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS \"{p}\" (\"id\" TEXT PRIMARY KEY, \"title\" TEXT NOT NULL, \"year\" INTEGER, \"region\" TEXT, \"exam_type\" TEXT, \"grade\" TEXT, \"subject\" TEXT, \"owner_id\" TEXT, \"owner_name\" TEXT, \"created_at\" TEXT, \"updated_at\" TEXT);
             CREATE TABLE IF NOT EXISTS \"{q}\" (\"paper_id\" TEXT NOT NULL, \"number\" INTEGER NOT NULL, \"qtype\" TEXT, \"stem\" TEXT, \"options\" TEXT, \"analysis\" TEXT, \"score\" REAL, \"difficulty\" REAL, \"chapter\" TEXT, \"points\" TEXT, \"created_at\" TEXT, \"updated_at\" TEXT, PRIMARY KEY (\"paper_id\",\"number\"));"
        ))?;
        for (i, paper) in list.iter().enumerate() {
            let created = format!(
                "2026-0{}-{:02}T09:12:00.000Z",
                (i % 6) + 1,
                (i * 3) % 27 + 1
            );
            let updated = format!("2026-11-{:02}T18:2{}:00.000Z", (i * 4) % 27 + 1, i % 9);
            conn.execute(
                &format!(
                    "INSERT INTO \"{p}\" (\"id\",\"title\",\"year\",\"region\",\"exam_type\",\"grade\",\"subject\",\"owner_id\",\"owner_name\",\"created_at\",\"updated_at\") VALUES (?1,?2,?3,?4,?5,?6,?7,'local','Lein',?8,?9)"
                ),
                params![paper.id, paper.title, paper.year, paper.region, paper.exam_type, paper.grade, paper_key_name(key), created, updated],
            )?;
            for question in &paper.questions {
                conn.execute(
                    &format!(
                        "INSERT INTO \"{q}\" (\"paper_id\",\"number\",\"qtype\",\"stem\",\"options\",\"analysis\",\"score\",\"difficulty\",\"chapter\",\"points\",\"created_at\",\"updated_at\") VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)"
                    ),
                    params![
                        paper.id,
                        question.number,
                        question.qtype,
                        question.stem,
                        serde_json::to_string(question.options).unwrap_or_else(|_| "[]".into()),
                        question.analysis,
                        question.score,
                        question.difficulty,
                        question.chapter,
                        serde_json::to_string(question.points).unwrap_or_else(|_| "[]".into()),
                        updated,
                        updated
                    ],
                )?;
            }
        }
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS \"handouts\" (\"id\" TEXT PRIMARY KEY, \"title\" TEXT, \"content\" TEXT, \"cover_count\" INTEGER, \"subject\" TEXT, \"owner_id\" TEXT, \"owner_name\" TEXT, \"updated_at\" TEXT);",
    )?;
    for (i, (title, subject, content)) in demo_handouts().into_iter().enumerate() {
        conn.execute(
            "INSERT INTO \"handouts\" (\"id\",\"title\",\"content\",\"cover_count\",\"subject\",\"owner_id\",\"owner_name\",\"updated_at\") VALUES (?1,?2,?3,?4,?5,'local','Lein',?6)",
            params![
                format!("h{}", i + 1),
                title,
                content,
                content.matches("{{").count() as i64,
                subject,
                format!("2026-11-{:02}T10:30:00.000Z", 20 + i)
            ],
        )?;
    }
    Ok(())
}

fn paper_key_name(key: &str) -> &'static str {
    match key {
        "gz_wl" => "高中物理",
        "gz_hx" => "高中化学",
        "gz_sx" => "高中数学",
        _ => "高中",
    }
}

fn demo_papers() -> Vec<PaperSeed> {
    vec![
        PaperSeed {
            key: "gz_wl",
            id: "p-cie-9702-2024-22",
            title: "CIE 9702/22 2024 年 5 月 物理",
            year: 2024,
            region: "剑桥国际",
            exam_type: "CIE",
            grade: "AS",
            questions: vec![
                q(
                    1,
                    "choice",
                    "A car of mass \\(m\\) accelerates uniformly from rest to speed \\(v\\) in time \\(t\\). Which expression gives the average useful power?",
                    &[
                        "A. \\(mv/t\\)",
                        "B. \\(mv^2/t\\)",
                        "C. \\(mv^2/2t\\)",
                        "D. \\(2mv^2/t\\)",
                    ],
                    "平均功率 \\(P = W/t = \\tfrac12 mv^2 / t\\)，故选 C。注意是「从静止匀加速」，功只算动能增量。",
                    1.0,
                    0.55,
                    "运动学与能量",
                    &["功率", "动能定理"],
                ),
                q(
                    2,
                    "choice",
                    "Two identical resistors are connected first in series, then in parallel across the same supply. The ratio \\(P_{\\text{series}} : P_{\\text{parallel}}\\) is",
                    &["A. 1 : 4", "B. 1 : 2", "C. 2 : 1", "D. 4 : 1"],
                    "串联 \\(R_s=2R\\)，并联 \\(R_p=R/2\\)；\\(P=V^2/R\\)，故比值为 \\((R/2)/(2R)=1:4\\)，选 A。",
                    1.0,
                    0.45,
                    "直流电路",
                    &["串并联", "电功率"],
                ),
                q(
                    3,
                    "fill",
                    "A stationary nucleus of \\(^{222}_{86}\\text{Rn}\\) emits an \\(\\alpha\\) particle. Determine the nucleon number and proton number of the daughter nucleus.",
                    &[],
                    "α 衰变：\\(A\\) 减 4、\\(Z\\) 减 2，子核为 \\(^{218}_{84}\\text{Po}\\)。核子数 218，质子数 84。",
                    2.0,
                    0.5,
                    "原子核物理",
                    &["α衰变", "核素符号"],
                ),
                q(
                    4,
                    "solve",
                    "A satellite orbits the Earth at radius \\(r\\). Show that the period \\(T\\) satisfies \\(T^2 = \\dfrac{4\\pi^2 r^3}{GM}\\) and calculate \\(T\\) for a geostationary orbit (\\(r = 4.23\\times10^7\\ \\text{m}\\), \\(M=5.97\\times10^{24}\\ \\text{kg}\\)).",
                    &[],
                    "由 \\(GMm/r^2 = m(4\\pi^2 r/T^2)\\) 得 \\(T^2=4\\pi^2r^3/(GM)\\)。代入数据得 \\(T\\approx 8.64\\times10^4\\ \\text{s}\\)，即 24 h。",
                    4.0,
                    0.62,
                    "圆周运动与引力",
                    &["万有引力", "同步卫星"],
                ),
                q(
                    5,
                    "solve",
                    "State and explain what is meant by the specific latent heat of vaporisation of water, and describe an experiment to measure it.",
                    &[],
                    "定义：1 kg 水在沸点下完全汽化所需吸收的热量，不改变温度。实验用绝热容器 + 电加热器，测 \\(IVt\\) 与冷凝水质量，\\(L=IVt/m\\)，需修正热损失。",
                    5.0,
                    0.68,
                    "热学",
                    &["潜热", "电加热法"],
                ),
                q(
                    6,
                    "choice",
                    "A wave of frequency 50 Hz travels along a string with speed 20 m s⁻¹. The phase difference between two points 0.30 m apart is",
                    &["A. 90°", "B. 180°", "C. 270°", "D. 360°"],
                    "\\(\\lambda = v/f = 0.40\\ \\text{m}\\)，0.30 m 对应 \\(3/4\\) 波长，相位差 270°，选 C。",
                    1.0,
                    0.52,
                    "波动",
                    &["波长", "相位差"],
                ),
            ],
        },
        PaperSeed {
            key: "gz_wl",
            id: "p-gk-2025-jia",
            title: "2025 年高考全国甲卷 物理",
            year: 2025,
            region: "全国甲卷",
            exam_type: "高考",
            grade: "高三",
            questions: vec![
                q(
                    14,
                    "choice",
                    "一物体沿直线运动，其 \\(v-t\\) 图像为过原点的直线。下列判断正确的是",
                    &[
                        "A. 加速度逐渐增大",
                        "B. 位移与时间成正比",
                        "C. 平均速度等于末速度的一半",
                        "D. 合外力逐渐增大",
                    ],
                    "匀加速直线运动，加速度恒定，位移 \\(x=\\tfrac12 at^2\\)，平均速度 \\(\\bar v = v/2\\)，故选 C。",
                    6.0,
                    0.42,
                    "直线运动",
                    &["v-t图像", "平均速度"],
                ),
                q(
                    15,
                    "choice",
                    "两个点电荷 \\(+q\\)、\\(-q\\) 相距 \\(2d\\)，在连线中点处的电场强度大小为",
                    &[
                        "A. 0",
                        "B. \\(kq/d^2\\)",
                        "C. \\(2kq/d^2\\)",
                        "D. \\(4kq/d^2\\)",
                    ],
                    "两点电荷在中点产生的场强同向，\\(E=2\\cdot kq/d^2\\)，选 C。",
                    6.0,
                    0.48,
                    "静电场",
                    &["点电荷场强", "叠加原理"],
                ),
                q(
                    16,
                    "fill",
                    "一理想变压器原、副线圈匝数比为 5:1，原线圈接 220 V 交流电源，副线圈接 \\(44\\ \\Omega\\) 电阻。副线圈电流为 ____ A。",
                    &[],
                    "\\(U_2=44\\ \\text{V}\\)，\\(I_2=U_2/R=1\\ \\text{A}\\)。",
                    6.0,
                    0.55,
                    "交变电流",
                    &["理想变压器", "欧姆定律"],
                ),
                q(
                    17,
                    "solve",
                    "质量为 \\(m\\) 的小球从高 \\(h\\) 处由静止释放，落入沙坑后陷入深度 \\(d\\) 停下。求沙坑对小球的平均阻力大小（用 \\(m,g,h,d\\) 表示）。",
                    &[],
                    "全程动能定理：\\(mg(h+d)-fd=0\\)，得 \\(f=mg(h+d)/d\\)。注意重力在沙坑内仍做功。",
                    10.0,
                    0.6,
                    "功与能",
                    &["动能定理", "平均阻力"],
                ),
            ],
        },
        PaperSeed {
            key: "gz_wl",
            id: "p-gz-wl-mock-03",
            title: "2026 届高三一模 物理（电磁感应专题）",
            year: 2026,
            region: "武汉市",
            exam_type: "一模",
            grade: "高三",
            questions: vec![
                q(
                    8,
                    "choice",
                    "穿过闭合回路的磁通量 \\(\\Phi\\) 随时间 \\(t\\) 变化的图像为一条斜率为负的直线，则回路中",
                    &[
                        "A. 感应电流恒定",
                        "B. 感应电流均匀增大",
                        "C. 无感应电流",
                        "D. 感应电流方向不断变化",
                    ],
                    "\\(\\Phi-t\\) 斜率恒定，\\(E=-\\Delta\\Phi/\\Delta t\\) 恒定，故感应电流恒定，选 A。",
                    4.0,
                    0.4,
                    "电磁感应",
                    &["法拉第定律", "感生电动势"],
                ),
                q(
                    9,
                    "choice",
                    "如图，导体棒在磁场中匀速切割磁感线，若速度加倍、磁场减半，感应电动势",
                    &["A. 不变", "B. 加倍", "C. 减半", "D. 变为 4 倍"],
                    "\\(E=BLv\\)，\\(v\\to2v\\)、\\(B\\to B/2\\)，故 \\(E\\) 不变，选 A。",
                    4.0,
                    0.38,
                    "电磁感应",
                    &["动生电动势", "切割磁感线"],
                ),
                q(
                    10,
                    "solve",
                    "水平导轨间距 \\(L=0.5\\ \\text{m}\\)，磁感应强度 \\(B=0.4\\ \\text{T}\\)，导体棒质量 \\(m=0.2\\ \\text{kg}\\)、电阻 \\(R=0.1\\ \\Omega\\)，以 \\(v_0=2\\ \\text{m/s}\\) 滑入磁场，导轨光滑。求导体棒最终速度与产生的焦耳热。",
                    &[],
                    "安培力做负功，动量守恒不适用，最终静止。由能量守恒 \\(Q=\\tfrac12 mv_0^2=0.4\\ \\text{J}\\)，最终速度为 0。",
                    12.0,
                    0.66,
                    "电磁感应",
                    &["安培力", "能量守恒"],
                ),
            ],
        },
        PaperSeed {
            key: "gz_hx",
            id: "p-gz-hx-2025-fj",
            title: "2025 年高考福建卷 化学",
            year: 2025,
            region: "福建",
            exam_type: "高考",
            grade: "高三",
            questions: vec![
                q(
                    1,
                    "choice",
                    "下列物质中，属于弱电解质的是",
                    &[
                        "A. \\(\\text{NaCl}\\)",
                        "B. \\(\\text{CH}_3\\text{COOH}\\)",
                        "C. \\(\\text{HCl}\\)",
                        "D. \\(\\text{NaOH}\\)",
                    ],
                    "醋酸在水中部分电离，是弱电解质；其余均为强电解质，选 B。",
                    3.0,
                    0.35,
                    "水溶液中的离子平衡",
                    &["弱电解质", "电离"],
                ),
                q(
                    2,
                    "choice",
                    "用 \\(0.100\\ \\text{mol/L}\\) \\(\\text{NaOH}\\) 滴定 \\(20.00\\ \\text{mL}\\) 未知浓度盐酸，消耗 \\(18.50\\ \\text{mL}\\)，则盐酸浓度为",
                    &[
                        "A. 0.0925 mol/L",
                        "B. 0.1000 mol/L",
                        "C. 0.1081 mol/L",
                        "D. 0.1850 mol/L",
                    ],
                    "\\(c_{\\text{HCl}}=0.100\\times18.50/20.00=0.0925\\ \\text{mol/L}\\)，选 A。",
                    3.0,
                    0.4,
                    "滴定实验",
                    &["中和滴定", "浓度计算"],
                ),
                q(
                    3,
                    "fill",
                    "写出铜与稀硝酸反应的离子方程式：____。",
                    &[],
                    "\\(3\\text{Cu}+8\\text{H}^++2\\text{NO}_3^-\\rightarrow 3\\text{Cu}^{2+}+2\\text{NO}\\uparrow+4\\text{H}_2\\text{O}\\)。注意稀硝酸产物为 NO。",
                    4.0,
                    0.5,
                    "金属与酸",
                    &["离子方程式", "稀硝酸"],
                ),
            ],
        },
        PaperSeed {
            key: "gz_sx",
            id: "p-gz-sx-2026-liankao",
            title: "2026 届高三联考 数学（解析几何）",
            year: 2026,
            region: "湖北省",
            exam_type: "联考",
            grade: "高三",
            questions: vec![
                q(
                    1,
                    "choice",
                    "双曲线 \\(\\dfrac{x^2}{9}-\\dfrac{y^2}{16}=1\\) 的渐近线方程为",
                    &[
                        "A. \\(y=\\pm\\dfrac43x\\)",
                        "B. \\(y=\\pm\\dfrac34x\\)",
                        "C. \\(y=\\pm\\dfrac{16}{9}x\\)",
                        "D. \\(y=\\pm\\dfrac{9}{16}x\\)",
                    ],
                    "\\(a=3, b=4\\)，渐近线 \\(y=\\pm bx/a=\\pm\\tfrac43x\\)，选 A。",
                    5.0,
                    0.35,
                    "圆锥曲线",
                    &["双曲线", "渐近线"],
                ),
                q(
                    2,
                    "solve",
                    "已知椭圆 \\(\\dfrac{x^2}{4}+y^2=1\\) 与直线 \\(y=kx+1\\) 交于 \\(A,B\\) 两点，求 \\(k\\) 的取值范围。",
                    &[],
                    "联立得 \\((1+4k^2)x^2+8kx=0\\) 有两个不同交点需 \\(\\Delta=64k^2>0\\)，即 \\(k\\neq0\\)。注意直线恒过 \\((0,1)\\)，也可由几何位置判断。",
                    12.0,
                    0.7,
                    "直线与圆锥曲线",
                    &["联立", "判别式"],
                ),
            ],
        },
    ]
}

fn demo_handouts() -> Vec<(&'static str, &'static str, String)> {
    vec![
        (
            "电磁感应 · 一轮复习讲义",
            "高中物理",
            "# 电磁感应\n\n## 1 法拉第电磁感应定律\n\n\\(E = n\\dfrac{\\Delta\\Phi}{\\Delta t}\\)\n\n- 磁通量变化是产生感应电动势的根源\n- 回路闭合才有感应电流\n\n{{EMF_DEMO_01}}\n\n## 2 动生电动势\n\n\\(E = BLv\\)（\\(B \\perp L \\perp v\\)）\n\n### 常见误区\n\n1. 把 \\(\\Delta\\Phi\\) 当成磁通量本身\n2. 忽略有效长度与有效速度\n".to_string(),
        ),
        (
            "热学实验 · 潜热测量",
            "高中物理",
            "# 比潜热测量\n\n## 实验原理\n\n\\(L = \\dfrac{IVt}{m}\\)\n\n- 用电加热器提供已知热量\n- 用电子天平称量冷凝水质量\n- 修正热损失与环境散热\n\n{{LATENT_HEAT_SETUP}}\n".to_string(),
        ),
        (
            "有机化学 · 官能团速查",
            "高中化学",
            "# 官能团与反应类型\n\n| 官能团 | 典型反应 |\n| --- | --- |\n| \\(-\\text{OH}\\) | 酯化、氧化 |\n| \\(-\\text{COOH}\\) | 中和、酯化 |\n| \\(-\\text{CHO}\\) | 银镜反应 |\n\n{{FUNCTIONAL_GROUPS}}\n".to_string(),
        ),
    ]
}
