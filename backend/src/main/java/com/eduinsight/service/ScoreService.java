package com.eduinsight.service;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.eduinsight.dto.ScoreItemRequest;
import com.eduinsight.dto.ScoreResponse;
import com.eduinsight.dto.ScoreUpsertRequest;
import com.eduinsight.entity.ExamQuestion;
import com.eduinsight.entity.StudentQuestionScore;
import com.eduinsight.mapper.ExamQuestionMapper;
import com.eduinsight.mapper.StudentQuestionScoreMapper;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.List;

@Service
@RequiredArgsConstructor
public class ScoreService {
    private final StudentQuestionScoreMapper scoreMapper;
    private final ExamQuestionMapper questionMapper;

    public List<ScoreResponse> list(Long examId, Long studentId) {
        List<ExamQuestion> questions = questionMapper.selectList(new LambdaQueryWrapper<ExamQuestion>()
                .eq(ExamQuestion::getExamId, examId)
                .orderByAsc(ExamQuestion::getQuestionNo));
        List<StudentQuestionScore> scores = scoreMapper.selectList(new LambdaQueryWrapper<StudentQuestionScore>()
                .eq(StudentQuestionScore::getExamId, examId)
                .eq(StudentQuestionScore::getStudentId, studentId));
        return questions.stream().map(question -> {
            StudentQuestionScore score = scores.stream()
                    .filter(item -> item.getQuestionId().equals(question.getId()))
                    .findFirst()
                    .orElse(null);
            ScoreResponse response = new ScoreResponse();
            response.setId(score == null ? null : score.getId());
            response.setQuestionId(question.getId());
            response.setQuestionNo(question.getQuestionNo());
            response.setQuestionText(question.getQuestionText());
            response.setFullScore(question.getFullScore());
            response.setScore(score == null ? null : score.getScore());
            return response;
        }).toList();
    }

    @Transactional
    public List<ScoreResponse> upsert(Long examId, Long studentId, ScoreUpsertRequest request) {
        for (ScoreItemRequest item : request.getScores()) {
            ExamQuestion question = questionMapper.selectById(item.getQuestionId());
            if (question == null || !examId.equals(question.getExamId())) {
                throw new IllegalArgumentException("题目不存在或不属于当前考试");
            }
            if (item.getScore().compareTo(question.getFullScore()) > 0) {
                throw new IllegalArgumentException("每题得分不能超过该题满分");
            }
            StudentQuestionScore score = scoreMapper.selectOne(new LambdaQueryWrapper<StudentQuestionScore>()
                    .eq(StudentQuestionScore::getExamId, examId)
                    .eq(StudentQuestionScore::getStudentId, studentId)
                    .eq(StudentQuestionScore::getQuestionId, item.getQuestionId()));
            if (score == null) {
                score = new StudentQuestionScore();
                score.setExamId(examId);
                score.setStudentId(studentId);
                score.setQuestionId(item.getQuestionId());
                score.setFullScore(question.getFullScore());
                score.setScore(item.getScore());
                scoreMapper.insert(score);
            } else {
                score.setFullScore(question.getFullScore());
                score.setScore(item.getScore());
                scoreMapper.updateById(score);
            }
        }
        return list(examId, studentId);
    }
}
