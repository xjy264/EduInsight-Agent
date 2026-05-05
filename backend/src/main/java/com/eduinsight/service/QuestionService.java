package com.eduinsight.service;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.eduinsight.ai.AiQuestionAnalysisResponse;
import com.eduinsight.ai.ParsedQuestion;
import com.eduinsight.common.JsonUtils;
import com.eduinsight.dto.QuestionRequest;
import com.eduinsight.dto.QuestionResponse;
import com.eduinsight.entity.ExamQuestion;
import com.eduinsight.mapper.ExamQuestionMapper;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.List;

@Service
@RequiredArgsConstructor
public class QuestionService {
    private final ExamQuestionMapper questionMapper;

    public List<QuestionResponse> listByExam(Long examId) {
        return questionMapper.selectList(new LambdaQueryWrapper<ExamQuestion>()
                        .eq(ExamQuestion::getExamId, examId)
                        .orderByAsc(ExamQuestion::getQuestionNo))
                .stream()
                .map(this::toResponse)
                .toList();
    }

    public ExamQuestion get(Long id) {
        ExamQuestion question = questionMapper.selectById(id);
        if (question == null) {
            throw new IllegalArgumentException("题目不存在");
        }
        return question;
    }

    public QuestionResponse create(Long examId, QuestionRequest request) {
        ExamQuestion question = new ExamQuestion();
        question.setExamId(examId);
        apply(question, request);
        questionMapper.insert(question);
        return toResponse(question);
    }

    public QuestionResponse update(Long questionId, QuestionRequest request) {
        ExamQuestion question = get(questionId);
        apply(question, request);
        questionMapper.updateById(question);
        return toResponse(get(questionId));
    }

    public void delete(Long questionId) {
        questionMapper.deleteById(questionId);
    }

    @Transactional
    public List<QuestionResponse> saveAiParsedQuestions(Long examId, AiQuestionAnalysisResponse response) {
        for (ParsedQuestion parsed : response.getQuestions()) {
            ExamQuestion question = new ExamQuestion();
            question.setExamId(examId);
            question.setQuestionNo(parsed.getQuestionNo());
            question.setQuestionText(parsed.getQuestionText());
            question.setFullScore(parsed.getFullScore());
            question.setQuestionType(parsed.getQuestionType());
            question.setMainKnowledgePoint(parsed.getMainKnowledgePoint());
            question.setSecondaryKnowledgePoints(JsonUtils.toJson(parsed.getSecondaryKnowledgePoints()));
            question.setAbilityDimensions(JsonUtils.toJson(parsed.getAbilityDimensions()));
            question.setDifficulty(parsed.getDifficulty());
            question.setAiConfidence(parsed.getConfidence());
            question.setAiReason(parsed.getReason());
            question.setTeacherConfirmed(false);
            questionMapper.insert(question);
        }
        return listByExam(examId);
    }

    private void apply(ExamQuestion question, QuestionRequest request) {
        question.setQuestionNo(request.getQuestionNo());
        question.setQuestionText(request.getQuestionText());
        question.setFullScore(request.getFullScore());
        question.setQuestionType(request.getQuestionType());
        question.setMainKnowledgePoint(request.getMainKnowledgePoint());
        question.setSecondaryKnowledgePoints(JsonUtils.toJson(request.getSecondaryKnowledgePoints()));
        question.setAbilityDimensions(JsonUtils.toJson(request.getAbilityDimensions()));
        question.setDifficulty(request.getDifficulty());
        question.setAiConfidence(request.getAiConfidence());
        question.setAiReason(request.getAiReason());
        question.setTeacherConfirmed(Boolean.TRUE.equals(request.getTeacherConfirmed()));
    }

    public QuestionResponse toResponse(ExamQuestion question) {
        QuestionResponse response = new QuestionResponse();
        response.setId(question.getId());
        response.setExamId(question.getExamId());
        response.setQuestionNo(question.getQuestionNo());
        response.setQuestionText(question.getQuestionText());
        response.setFullScore(question.getFullScore());
        response.setQuestionType(question.getQuestionType());
        response.setMainKnowledgePoint(question.getMainKnowledgePoint());
        response.setSecondaryKnowledgePoints(JsonUtils.readStringList(question.getSecondaryKnowledgePoints()));
        response.setAbilityDimensions(JsonUtils.readStringList(question.getAbilityDimensions()));
        response.setDifficulty(question.getDifficulty());
        response.setAiConfidence(question.getAiConfidence());
        response.setAiReason(question.getAiReason());
        response.setTeacherConfirmed(question.getTeacherConfirmed());
        return response;
    }
}
