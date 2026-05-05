package com.eduinsight.report;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.eduinsight.ai.AiService;
import com.eduinsight.analysis.AnalysisService;
import com.eduinsight.common.JsonUtils;
import com.eduinsight.dto.ReportGenerateResponse;
import com.eduinsight.dto.ReportUpdateRequest;
import com.eduinsight.dto.StudentAnalysisResponse;
import com.eduinsight.entity.Exam;
import com.eduinsight.entity.LearningReport;
import com.eduinsight.entity.Student;
import com.eduinsight.mapper.ExamMapper;
import com.eduinsight.mapper.LearningReportMapper;
import com.eduinsight.mapper.StudentMapper;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;

import java.util.List;

@Service
@RequiredArgsConstructor
public class ReportService {
    private final LearningReportMapper reportMapper;
    private final StudentMapper studentMapper;
    private final ExamMapper examMapper;
    private final AnalysisService analysisService;
    private final AiService aiService;

    public ReportGenerateResponse generate(Long studentId, Long examId) {
        Student student = studentMapper.selectById(studentId);
        Exam exam = examMapper.selectById(examId);
        if (student == null || exam == null) {
            throw new IllegalArgumentException("学生或考试不存在");
        }
        StudentAnalysisResponse analysis = analysisService.analyzeStudentExam(studentId, examId);
        String analysisJson = JsonUtils.toJson(analysis);
        String content = aiService.generateStudentReport(analysisJson);
        LearningReport report = new LearningReport();
        report.setStudentId(studentId);
        report.setExamId(examId);
        report.setReportType("STUDENT");
        report.setReportTitle(student.getName() + " - " + exam.getExamName() + "学情报告");
        report.setReportContent(content);
        report.setReportDataJson(analysisJson);
        reportMapper.insert(report);
        return new ReportGenerateResponse(report, analysis);
    }

    public LearningReport get(Long reportId) {
        LearningReport report = reportMapper.selectById(reportId);
        if (report == null) {
            throw new IllegalArgumentException("报告不存在");
        }
        return report;
    }

    public LearningReport update(Long reportId, ReportUpdateRequest request) {
        LearningReport report = get(reportId);
        report.setReportTitle(request.getReportTitle());
        report.setReportContent(request.getReportContent());
        reportMapper.updateById(report);
        return get(reportId);
    }

    public List<LearningReport> listByStudent(Long studentId) {
        return reportMapper.selectList(new LambdaQueryWrapper<LearningReport>()
                .eq(LearningReport::getStudentId, studentId)
                .orderByDesc(LearningReport::getCreatedAt));
    }
}
