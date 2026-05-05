package com.eduinsight.service;

import com.eduinsight.dto.ExamRequest;
import com.eduinsight.entity.Exam;
import com.eduinsight.mapper.ExamMapper;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;

import java.util.List;

@Service
@RequiredArgsConstructor
public class ExamService {
    private final ExamMapper examMapper;

    public List<Exam> list() {
        return examMapper.selectList(null);
    }

    public Exam get(Long id) {
        Exam exam = examMapper.selectById(id);
        if (exam == null) {
            throw new IllegalArgumentException("考试不存在");
        }
        return exam;
    }

    public Exam create(ExamRequest request) {
        Exam exam = new Exam();
        apply(exam, request);
        examMapper.insert(exam);
        return exam;
    }

    public Exam update(Long id, ExamRequest request) {
        Exam exam = get(id);
        apply(exam, request);
        examMapper.updateById(exam);
        return get(id);
    }

    public void delete(Long id) {
        examMapper.deleteById(id);
    }

    private void apply(Exam exam, ExamRequest request) {
        exam.setExamName(request.getExamName());
        exam.setSubject(request.getSubject());
        exam.setGrade(request.getGrade());
        exam.setClassName(request.getClassName());
        exam.setExamDate(request.getExamDate());
        exam.setDescription(request.getDescription());
    }
}
