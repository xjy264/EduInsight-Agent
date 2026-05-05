USE eduinsight;

INSERT INTO student (id, name, student_no, grade, class_name, gender, remark) VALUES
(1, '林一鸣', 'S2026001', '初二', '2班', '男', 'Mock 演示学生'),
(2, '周若涵', 'S2026002', '初二', '2班', '女', 'Mock 演示学生'),
(3, '陈思远', 'S2026003', '初二', '2班', '男', 'Mock 演示学生');

INSERT INTO exam (id, exam_name, subject, grade, class_name, exam_date, description) VALUES
(1, '初二数学期中考试', '数学', '初二', '2班', '2026-04-20', 'EduInsight MVP 演示考试');

INSERT INTO exam_question (
  id, exam_id, question_no, question_text, full_score, question_type,
  main_knowledge_point, secondary_knowledge_points, ability_dimensions,
  difficulty, ai_confidence, ai_reason, teacher_confirmed
) VALUES
(1, 1, '1', '计算：-3 + 8 - 5。', 5, '计算题', '有理数运算', JSON_ARRAY('整数加减'), JSON_ARRAY('运算能力'), '简单', 0.9200, '题干为基础数值计算，主要考查有理数加减。', 1),
(2, 1, '2', '解方程：2x + 5 = 17。', 8, '计算题', '一元一次方程', JSON_ARRAY('等式性质'), JSON_ARRAY('运算能力', '推理能力'), '简单', 0.9100, '题干要求解一元一次方程。', 1),
(3, 1, '3', '已知一次函数 y = 2x - 1，求 x = 3 时的函数值。', 8, '填空题', '一次函数', JSON_ARRAY('函数值'), JSON_ARRAY('模型理解', '运算能力'), '中等', 0.8900, '题干围绕一次函数代入求值。', 1),
(4, 1, '4', '如图，三角形 ABC 中，∠A = 60°，∠B = 50°，求∠C。', 8, '解答题', '三角形内角和', JSON_ARRAY('角度计算'), JSON_ARRAY('空间观念', '推理能力'), '简单', 0.8800, '题干考查三角形内角和定理。', 1),
(5, 1, '5', '某班数学成绩的平均数为 82 分，中位数为 85 分，请说明这两个统计量的含义。', 10, '简答题', '数据统计', JSON_ARRAY('平均数', '中位数'), JSON_ARRAY('数据分析', '表达能力'), '中等', 0.8600, '题干要求解释统计量含义。', 1),
(6, 1, '6', '解不等式 3x - 2 > 10，并在数轴上表示解集。', 12, '解答题', '一元一次不等式', JSON_ARRAY('数轴表示'), JSON_ARRAY('运算能力', '表达能力'), '中等', 0.9000, '题干考查不等式求解和解集表示。', 1),
(7, 1, '7', '某商店文具盒打八折后售价 24 元，求原价。', 12, '应用题', '百分数应用', JSON_ARRAY('折扣问题', '方程建模'), JSON_ARRAY('建模能力', '运算能力'), '中等', 0.8700, '题干为折扣应用问题，需要建立数量关系。', 1),
(8, 1, '8', '已知矩形长为 x+3，宽为 x-1，面积为 45，求 x 的值并说明结果是否符合题意。', 17, '综合题', '一元二次方程应用', JSON_ARRAY('矩形面积', '实际问题检验'), JSON_ARRAY('建模能力', '推理能力', '运算能力'), '较难', 0.8400, '题干包含几何面积建模和方程求解。', 1);

INSERT INTO student_question_score (student_id, exam_id, question_id, score, full_score) VALUES
(1, 1, 1, 5, 5), (1, 1, 2, 7, 8), (1, 1, 3, 6, 8), (1, 1, 4, 8, 8),
(1, 1, 5, 6, 10), (1, 1, 6, 8, 12), (1, 1, 7, 7, 12), (1, 1, 8, 8, 17),
(2, 1, 1, 5, 5), (2, 1, 2, 8, 8), (2, 1, 3, 8, 8), (2, 1, 4, 7, 8),
(2, 1, 5, 9, 10), (2, 1, 6, 10, 12), (2, 1, 7, 9, 12), (2, 1, 8, 12, 17),
(3, 1, 1, 4, 5), (3, 1, 2, 5, 8), (3, 1, 3, 4, 8), (3, 1, 4, 6, 8),
(3, 1, 5, 5, 10), (3, 1, 6, 6, 12), (3, 1, 7, 4, 12), (3, 1, 8, 5, 17);

INSERT INTO student_exam_summary (student_id, exam_id, total_score, full_score, score_rate, class_rank, remark) VALUES
(1, 1, 55, 80, 0.6875, 2, 'Mock 汇总'),
(2, 1, 68, 80, 0.8500, 1, 'Mock 汇总'),
(3, 1, 39, 80, 0.4875, 3, 'Mock 汇总');

INSERT INTO learning_report (student_id, exam_id, report_type, report_title, report_content, report_data_json) VALUES
(1, 1, 'STUDENT', '林一鸣 - 初二数学期中考试学情报告',
'# 林一鸣 - 初二数学期中考试学情报告

## 总体表现
本次考试总分 55 分，满分 80 分，得分率为 68.75%。整体基础题完成较好，但在应用题和综合题上仍有提升空间。

## 薄弱知识点
需要重点关注百分数应用、一元二次方程应用和数据统计相关表达。

## 学习建议
建议先复盘错题中的数量关系，再进行同类题变式训练。', JSON_OBJECT('source', 'mock'));
