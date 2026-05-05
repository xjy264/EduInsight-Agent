package com.eduinsight.analysis;

import com.eduinsight.common.JsonUtils;
import com.eduinsight.dto.StudentAnalysisResponse;
import com.eduinsight.entity.ExamQuestion;
import com.eduinsight.entity.StudentQuestionScore;
import org.junit.jupiter.api.Test;

import java.math.BigDecimal;
import java.util.List;

import static org.assertj.core.api.Assertions.assertThat;

class AnalysisServiceTest {

    @Test
    void buildAnalysisReturnsInsufficientMessageWhenNoScores() {
        AnalysisService service = new AnalysisService(null, null, null, null);

        StudentAnalysisResponse response = service.buildAnalysis(1L, 1L, List.of(question(1L, "计算题", "有理数", "[]", "5")), List.of());

        assertThat(response.isDataInsufficient()).isTrue();
        assertThat(response.getMessage()).contains("暂无逐题得分");
        assertThat(response.getWeakQuestionTypes()).isEmpty();
    }

    @Test
    void buildAnalysisFindsWeakTypesAndKnowledgePointsBelowTotalRate() {
        AnalysisService service = new AnalysisService(null, null, null, null);
        List<ExamQuestion> questions = List.of(
                question(1L, "计算题", "有理数", JsonUtils.toJson(List.of("整数加减")), "10"),
                question(2L, "应用题", "百分数应用", JsonUtils.toJson(List.of("折扣问题")), "10"),
                question(3L, "应用题", "方程建模", JsonUtils.toJson(List.of("实际问题")), "10")
        );
        List<StudentQuestionScore> scores = List.of(
                score(1L, "9"),
                score(2L, "3"),
                score(3L, "6")
        );

        StudentAnalysisResponse response = service.buildAnalysis(1L, 1L, questions, scores);

        assertThat(response.getTotalScore()).isEqualByComparingTo("18");
        assertThat(response.getFullScore()).isEqualByComparingTo("30");
        assertThat(response.getScoreRate()).isEqualByComparingTo("0.6000");
        assertThat(response.getWeakQuestionTypes()).extracting("name").containsExactly("应用题");
        assertThat(response.getWeakKnowledgePoints()).extracting("name").contains("百分数应用", "折扣问题");
        assertThat(response.getQuestionTypeRates())
                .filteredOn(metric -> metric.getName().equals("计算题"))
                .first()
                .extracting("smallSample")
                .isEqualTo(true);
    }

    private ExamQuestion question(Long id, String type, String point, String secondaryPoints, String fullScore) {
        ExamQuestion question = new ExamQuestion();
        question.setId(id);
        question.setQuestionType(type);
        question.setMainKnowledgePoint(point);
        question.setSecondaryKnowledgePoints(secondaryPoints);
        question.setFullScore(new BigDecimal(fullScore));
        return question;
    }

    private StudentQuestionScore score(Long questionId, String score) {
        StudentQuestionScore item = new StudentQuestionScore();
        item.setQuestionId(questionId);
        item.setScore(new BigDecimal(score));
        return item;
    }
}
