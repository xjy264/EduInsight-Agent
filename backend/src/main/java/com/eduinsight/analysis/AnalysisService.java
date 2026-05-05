package com.eduinsight.analysis;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.eduinsight.common.JsonUtils;
import com.eduinsight.dto.ClassSummaryResponse;
import com.eduinsight.dto.MetricDTO;
import com.eduinsight.dto.StudentAnalysisResponse;
import com.eduinsight.entity.Exam;
import com.eduinsight.entity.ExamQuestion;
import com.eduinsight.entity.Student;
import com.eduinsight.entity.StudentQuestionScore;
import com.eduinsight.mapper.ExamMapper;
import com.eduinsight.mapper.ExamQuestionMapper;
import com.eduinsight.mapper.StudentMapper;
import com.eduinsight.mapper.StudentQuestionScoreMapper;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

@Service
@RequiredArgsConstructor
public class AnalysisService {
    private final ExamQuestionMapper questionMapper;
    private final StudentQuestionScoreMapper scoreMapper;
    private final StudentMapper studentMapper;
    private final ExamMapper examMapper;

    public StudentAnalysisResponse analyzeStudentExam(Long studentId, Long examId) {
        List<ExamQuestion> questions = questionMapper.selectList(new LambdaQueryWrapper<ExamQuestion>()
                .eq(ExamQuestion::getExamId, examId));
        List<StudentQuestionScore> scores = scoreMapper.selectList(new LambdaQueryWrapper<StudentQuestionScore>()
                .eq(StudentQuestionScore::getStudentId, studentId)
                .eq(StudentQuestionScore::getExamId, examId));
        return buildAnalysis(studentId, examId, questions, scores);
    }

    public StudentAnalysisResponse buildAnalysis(
            Long studentId,
            Long examId,
            List<ExamQuestion> questions,
            List<StudentQuestionScore> scores
    ) {
        StudentAnalysisResponse response = new StudentAnalysisResponse();
        response.setStudentId(studentId);
        response.setExamId(examId);
        BigDecimal fullScore = questions.stream()
                .map(ExamQuestion::getFullScore)
                .reduce(BigDecimal.ZERO, BigDecimal::add);
        BigDecimal totalScore = scores.stream()
                .map(StudentQuestionScore::getScore)
                .reduce(BigDecimal.ZERO, BigDecimal::add);
        response.setFullScore(fullScore);
        response.setTotalScore(totalScore);
        response.setScoreRate(rate(totalScore, fullScore));

        if (scores.isEmpty()) {
            response.setDataInsufficient(true);
            response.setMessage("该学生暂无逐题得分，无法生成题型级或知识点级薄弱项结论。");
            return response;
        }

        Map<Long, StudentQuestionScore> scoreByQuestion = new HashMap<>();
        for (StudentQuestionScore score : scores) {
            scoreByQuestion.put(score.getQuestionId(), score);
        }
        response.setQuestionTypeRates(buildTypeMetrics(questions, scoreByQuestion));
        response.setKnowledgePointRates(buildKnowledgeMetrics(questions, scoreByQuestion));
        response.setWeakQuestionTypes(findWeak(response.getQuestionTypeRates(), response.getScoreRate()));
        response.setWeakKnowledgePoints(findWeak(response.getKnowledgePointRates(), response.getScoreRate()));
        response.setAdvantageQuestionTypes(response.getQuestionTypeRates().stream()
                .filter(metric -> metric.getScoreRate().compareTo(response.getScoreRate()) >= 0)
                .sorted(Comparator.comparing(MetricDTO::getScoreRate).reversed())
                .limit(3)
                .toList());
        response.setMessage("分析完成");
        return response;
    }

    public List<Map<String, String>> listClasses() {
        Map<String, Map<String, String>> classes = new LinkedHashMap<>();
        for (Student student : studentMapper.selectList(null)) {
            String key = student.getGrade() + "::" + student.getClassName();
            Map<String, String> value = new LinkedHashMap<>();
            value.put("grade", student.getGrade());
            value.put("className", student.getClassName());
            classes.putIfAbsent(key, value);
        }
        return new ArrayList<>(classes.values());
    }

    public ClassSummaryResponse classSummary(Long examId) {
        Exam exam = examMapper.selectById(examId);
        if (exam == null) {
            throw new IllegalArgumentException("考试不存在");
        }
        List<Student> students = studentMapper.selectList(new LambdaQueryWrapper<Student>()
                .eq(Student::getGrade, exam.getGrade())
                .eq(Student::getClassName, exam.getClassName()));
        List<StudentAnalysisResponse> analyses = students.stream()
                .map(student -> analyzeStudentExam(student.getId(), examId))
                .filter(item -> !item.isDataInsufficient())
                .toList();

        ClassSummaryResponse response = new ClassSummaryResponse();
        response.setExamId(examId);
        response.setGrade(exam.getGrade());
        response.setClassName(exam.getClassName());
        response.setStudentCount(analyses.size());
        response.setFullScore(analyses.isEmpty() ? BigDecimal.ZERO : analyses.get(0).getFullScore());
        response.setAverageScore(analyses.stream()
                .map(StudentAnalysisResponse::getTotalScore)
                .reduce(BigDecimal.ZERO, BigDecimal::add)
                .divide(BigDecimal.valueOf(Math.max(analyses.size(), 1)), 2, RoundingMode.HALF_UP));
        response.setHighFrequencyWeakQuestionTypes(frequency(analyses, true));
        response.setHighFrequencyWeakKnowledgePoints(frequency(analyses, false));
        response.setSummaryText(buildClassText(response));
        return response;
    }

    private List<MetricDTO> buildTypeMetrics(List<ExamQuestion> questions, Map<Long, StudentQuestionScore> scoreByQuestion) {
        Map<String, Accumulator> map = new HashMap<>();
        for (ExamQuestion question : questions) {
            if (question.getQuestionType() == null || question.getQuestionType().isBlank()) {
                continue;
            }
            StudentQuestionScore score = scoreByQuestion.get(question.getId());
            if (score == null) {
                continue;
            }
            map.computeIfAbsent(question.getQuestionType(), key -> new Accumulator())
                    .add(score.getScore(), question.getFullScore());
        }
        return toMetrics(map);
    }

    private List<MetricDTO> buildKnowledgeMetrics(List<ExamQuestion> questions, Map<Long, StudentQuestionScore> scoreByQuestion) {
        Map<String, Accumulator> map = new HashMap<>();
        for (ExamQuestion question : questions) {
            StudentQuestionScore score = scoreByQuestion.get(question.getId());
            if (score == null) {
                continue;
            }
            List<String> points = new ArrayList<>();
            if (question.getMainKnowledgePoint() != null && !question.getMainKnowledgePoint().isBlank()) {
                points.add(question.getMainKnowledgePoint());
            }
            points.addAll(JsonUtils.readStringList(question.getSecondaryKnowledgePoints()));
            for (String point : points.stream().filter(item -> item != null && !item.isBlank()).distinct().toList()) {
                map.computeIfAbsent(point, key -> new Accumulator()).add(score.getScore(), question.getFullScore());
            }
        }
        return toMetrics(map);
    }

    private List<MetricDTO> toMetrics(Map<String, Accumulator> map) {
        return map.entrySet().stream()
                .map(entry -> {
                    Accumulator acc = entry.getValue();
                    return new MetricDTO(entry.getKey(), acc.score, acc.fullScore, rate(acc.score, acc.fullScore), acc.count, acc.count == 1);
                })
                .sorted(Comparator.comparing(MetricDTO::getScoreRate))
                .toList();
    }

    private List<MetricDTO> findWeak(List<MetricDTO> metrics, BigDecimal totalRate) {
        return metrics.stream()
                .filter(metric -> metric.getScoreRate().compareTo(totalRate) < 0)
                .sorted(Comparator.comparing(MetricDTO::getScoreRate))
                .limit(3)
                .toList();
    }

    private List<MetricDTO> frequency(List<StudentAnalysisResponse> analyses, boolean byType) {
        Map<String, Integer> counts = new HashMap<>();
        for (StudentAnalysisResponse analysis : analyses) {
            List<MetricDTO> weak = byType ? analysis.getWeakQuestionTypes() : analysis.getWeakKnowledgePoints();
            for (MetricDTO metric : weak) {
                counts.merge(metric.getName(), 1, Integer::sum);
            }
        }
        int studentCount = Math.max(analyses.size(), 1);
        return counts.entrySet().stream()
                .map(entry -> new MetricDTO(
                        entry.getKey(),
                        BigDecimal.valueOf(entry.getValue()),
                        BigDecimal.valueOf(studentCount),
                        rate(BigDecimal.valueOf(entry.getValue()), BigDecimal.valueOf(studentCount)),
                        entry.getValue(),
                        false
                ))
                .sorted(Comparator.comparing(MetricDTO::getScore).reversed())
                .limit(5)
                .toList();
    }

    private String buildClassText(ClassSummaryResponse response) {
        if (response.getStudentCount() == 0) {
            return "当前考试暂无可用于班级分析的逐题得分数据。";
        }
        return "本次考试班级平均分为 " + response.getAverageScore() + " 分。高频薄弱题型主要集中在 "
                + names(response.getHighFrequencyWeakQuestionTypes()) + "；高频薄弱知识点主要集中在 "
                + names(response.getHighFrequencyWeakKnowledgePoints()) + "。建议教师优先围绕这些维度开展错题讲评和分层练习。";
    }

    private String names(List<MetricDTO> metrics) {
        if (metrics.isEmpty()) {
            return "暂无明显高频薄弱项";
        }
        return String.join("、", metrics.stream().map(MetricDTO::getName).toList());
    }

    private static BigDecimal rate(BigDecimal score, BigDecimal fullScore) {
        if (fullScore == null || fullScore.compareTo(BigDecimal.ZERO) == 0) {
            return BigDecimal.ZERO;
        }
        return score.divide(fullScore, 4, RoundingMode.HALF_UP);
    }

    private static class Accumulator {
        private BigDecimal score = BigDecimal.ZERO;
        private BigDecimal fullScore = BigDecimal.ZERO;
        private int count = 0;

        private void add(BigDecimal score, BigDecimal fullScore) {
            this.score = this.score.add(score);
            this.fullScore = this.fullScore.add(fullScore);
            this.count++;
        }
    }
}
